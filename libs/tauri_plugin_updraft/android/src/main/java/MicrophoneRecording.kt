package aero.updraft.mobile

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.AudioTimestamp
import android.media.MediaRecorder.AudioSource
import android.os.Build
import app.tauri.Logger
import app.tauri.annotation.InvokeArg
import app.tauri.plugin.Channel
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile

@InvokeArg
class StartAudioArgs {
    lateinit var path: String
    lateinit var segment: String
    lateinit var application: String
    lateinit var events: Channel
    var previousBytes: Long = 0
}

internal fun Context.hasMicrophoneAccess() =
    checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED

internal class AudioLimit(val reason: String) : IOException(reason)

/** Includes the open debug file and all previous segments in the same budget. */
internal fun remainingAudioBytes(used: Long, free: Long, pending: Int): Long {
    val budget = 1_000_000_000L - used
    val space = free - 500_000_000L
    if (pending > minOf(budget, space)) {
        throw AudioLimit(if (budget <= space) "budget" else "reserve")
    }
    return minOf(budget, space) - pending
}

/** One segment. Only the capture thread touches the microphone, encoder, and file. */
internal class MicrophoneRecording(private val context: Context, private val args: StartAudioArgs) {
    private val data = File(args.path)
    private val segment = File(data.parentFile, args.segment)
    private val partial = File(data.parentFile, "${args.segment}.part")
    private var bytes = 0L
    private var frames = 0L
    @Volatile var stopping = false
    @Volatile var interrupted = false

    private fun remaining(pending: Int): Long {
        val used = args.previousBytes + data.length() + bytes
        return remainingAudioBytes(used, data.usableSpace, pending)
    }

    fun event(state: String, stamp: AudioTimestamp? = null, low: Boolean = false) = mapOf(
        "state" to state,
        "segment" to args.segment,
        "frames" to frames,
        "bytes" to bytes,
        "low" to low,
        "timeNanos" to (stamp?.nanoTime ?: System.nanoTime()),
        "captureFrame" to stamp?.framePosition
    )

    fun record(): Map<String, Any?> {
        if (stopping) return event("stopped")
        val state = try {
            capture()
        } catch (limit: AudioLimit) {
            limit.reason
        } catch (_: SecurityException) {
            "permission"
        } catch (error: Exception) {
            Logger.error("Updraft", "Microphone recording failed", error)
            "failed"
        }
        return event(state)
    }

    @SuppressLint("MissingPermission")
    private fun capture(): String {
        checkPermission()
        remaining(FINISH_RESERVE)
        val manager = context.getSystemService(AudioManager::class.java)
        val support = manager.getProperty(AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED)
        val source = if (support == "true") AudioSource.UNPROCESSED else AudioSource.VOICE_RECOGNITION
        val channel = AudioFormat.CHANNEL_IN_MONO
        val encoding = AudioFormat.ENCODING_PCM_16BIT
        val minimum = AudioRecord.getMinBufferSize(SAMPLE_RATE, channel, encoding)
        check(minimum > 0)
        val mic = AudioRecord(source, SAMPLE_RATE, channel, encoding, maxOf(minimum, SAMPLE_RATE * 2))
        try {
            check(mic.state == AudioRecord.STATE_INITIALIZED)
            val tags = listOf(
                "MANUFACTURER=${Build.MANUFACTURER}",
                "MODEL=${Build.MODEL}",
                "ANDROID_VERSION=${Build.VERSION.RELEASE}",
                "APPLICATION=${args.application}",
                "AUDIO_SOURCE=${mic.audioSource}"
            )
            check(!segment.exists() && partial.createNewFile())
            val result = RandomAccessFile(partial, "rw").use { output ->
                FlacWriter(tags) { block ->
                    remaining(block.size)
                    output.write(block)
                    bytes += block.size
                }.use { encoder ->
                    encoder.start()
                    mic.startRecording()
                    check(mic.recordingState == AudioRecord.RECORDSTATE_RECORDING)
                    val reason = read(mic, manager, encoder)
                    mic.stop()
                    if (frames > 0) encoder.finish(output)
                    reason
                }
            }
            if (frames == 0L) check(partial.delete()) else check(partial.renameTo(segment))
            return result
        } finally {
            mic.release()
        }
    }

    private fun checkPermission() {
        if (!context.hasMicrophoneAccess()) {
            throw SecurityException()
        }
    }

    private fun read(mic: AudioRecord, manager: AudioManager, encoder: FlacWriter): String {
        val samples = ByteArray(4096)
        var lastRead = System.nanoTime()
        var reportAt = 0L
        var warned = false
        while (!stopping) {
            val now = System.nanoTime()
            if (now - lastRead > 1_000_000_000L) return "gap"
            val count = mic.read(samples, 0, samples.size, AudioRecord.READ_NON_BLOCKING)
            check(count >= 0)
            if (count == 0) {
                Thread.sleep(10)
                continue
            }
            lastRead = now
            val remaining = try {
                remaining(FINISH_RESERVE + count)
            } catch (limit: AudioLimit) {
                return limit.reason
            }
            encoder.append(samples, count)
            frames = encoder.frames
            val low = remaining <= 100_000_000L
            if (frames >= reportAt || low != warned) {
                checkPermission()
                if (manager.isMicrophoneMute) return "permission"
                val silenced = Build.VERSION.SDK_INT >= 29 &&
                    mic.activeRecordingConfiguration?.isClientSilenced == true
                if (silenced) return "gap"
                val stamp = AudioTimestamp()
                val code = mic.getTimestamp(stamp, AudioTimestamp.TIMEBASE_MONOTONIC)
                val anchor = stamp.takeIf { code == AudioRecord.SUCCESS && it.nanoTime > 0 }
                args.events.sendObject(event("recording", anchor, low))
                reportAt = frames + SAMPLE_RATE
                warned = low
            }
        }
        return if (interrupted) "gap" else "stopped"
    }

    private companion object {
        // Leave room for queued PCM, the last FLAC block, and file metadata.
        const val FINISH_RESERVE = 131_072
    }
}
