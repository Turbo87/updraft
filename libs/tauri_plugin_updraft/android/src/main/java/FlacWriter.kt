package aero.updraft.mobile

import android.media.MediaCodec
import android.media.MediaFormat
import java.io.Closeable
import java.io.RandomAccessFile
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.security.MessageDigest

internal const val SAMPLE_RATE = 48_000

/** Keeps STREAMINFO from the encoder and replaces its optional tags with one comment block. */
internal fun flacHeader(config: ByteArray, tags: List<String>): ByteArray {
    val streamInfo = when (config.size) {
        34 -> config
        else -> {
            require(config.size >= 42 && String(config, 0, 4, Charsets.US_ASCII) == "fLaC")
            require(config[4].toInt() and 127 == 0 && config[7].toInt() == 34)
            config.copyOfRange(8, 42)
        }
    }
    val vendor = "Updraft".toByteArray()
    val comments = tags.map { it.toByteArray() }
    val length = 8 + vendor.size + comments.sumOf { 4 + it.size }
    // FLAC block headers are big-endian. Vorbis string lengths are little-endian.
    return ByteBuffer.allocate(46 + length).apply {
        put("fLaC".toByteArray())
        putInt(34)
        put(streamInfo)
        putInt((0x84 shl 24) or length)
        order(ByteOrder.LITTLE_ENDIAN)
        putInt(vendor.size)
        put(vendor)
        putInt(comments.size)
        for (comment in comments) {
            putInt(comment.size)
            put(comment)
        }
    }.array()
}

/** Feeds mono PCM to the Android encoder. The caller owns the output stream. */
internal class FlacWriter(
    private val tags: List<String>,
    private val write: (ByteArray) -> Unit
) : Closeable {
    private val encoder = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_AUDIO_FLAC)
    private val digest = MessageDigest.getInstance("MD5")
    private val info = MediaCodec.BufferInfo()
    private var headerWritten = false
    var frames = 0L
        private set

    private val presentationTimeUs get() = frames * 1_000_000 / SAMPLE_RATE

    fun start() {
        val format = MediaFormat.createAudioFormat(MediaFormat.MIMETYPE_AUDIO_FLAC, SAMPLE_RATE, 1)
        format.setInteger(MediaFormat.KEY_FLAC_COMPRESSION_LEVEL, 3)
        encoder.configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        encoder.start()
    }

    fun append(samples: ByteArray, count: Int) {
        digest.update(samples, 0, count)
        var offset = 0
        while (offset < count) {
            val index = inputBuffer()
            val buffer = checkNotNull(encoder.getInputBuffer(index))
            val size = minOf(buffer.remaining(), count - offset) and -2
            check(size > 0)
            buffer.put(samples, offset, size)
            encoder.queueInputBuffer(index, 0, size, presentationTimeUs, 0)
            frames += size / 2
            offset += size
            drain(false)
        }
    }

    fun finish(output: RandomAccessFile) {
        val index = inputBuffer()
        encoder.queueInputBuffer(index, 0, 0, presentationTimeUs, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
        drain(true)
        check(headerWritten)

        // Streaming encoders leave the sample count and PCM checksum unset.
        // STREAMINFO packs the 36-bit count after the format fields.
        output.seek(18)
        val format = output.readLong() and (-1L shl 36)
        output.seek(18)
        output.writeLong(format or frames)
        output.write(digest.digest())
    }

    private fun inputBuffer(): Int {
        repeat(50) {
            val index = encoder.dequeueInputBuffer(10_000)
            if (index >= 0) return index
            drain(false)
        }
        error("The FLAC encoder stopped accepting samples")
    }

    private fun drain(finishing: Boolean) {
        val deadline = System.nanoTime() + 500_000_000
        while (System.nanoTime() < deadline) {
            val index = encoder.dequeueOutputBuffer(info, if (finishing) 10_000 else 0)
            if (index == MediaCodec.INFO_TRY_AGAIN_LATER && !finishing) return
            if (index < 0) continue
            try {
                if (info.size > 0) {
                    val bytes = ByteArray(info.size)
                    checkNotNull(encoder.getOutputBuffer(index)).get(bytes)
                    if (info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG != 0) {
                        check(!headerWritten)
                        write(flacHeader(bytes, tags))
                        headerWritten = true
                    } else {
                        check(headerWritten)
                        write(bytes)
                    }
                }
            } finally {
                encoder.releaseOutputBuffer(index, false)
            }
            if (info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0) return
        }
        error("The FLAC encoder did not finish")
    }

    override fun close() = encoder.release()
}
