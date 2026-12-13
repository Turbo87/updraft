package aero.updraft

import android.os.Bundle
import android.view.ViewGroup
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.updateLayoutParams
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

class MainActivity : TauriActivity() {
  private var webView: WebView? = null
  private val safeAreaBridge = SafeAreaBridge()

  /**
   * Returns the webview to the previous page when the pilot presses Back.
   *
   * This callback is a workaround for Tauri 2.13. Tauri's `AppPlugin` registers
   * its own back callback only on the first activity of the process. Android
   * removes that callback when it destroys the activity. Without this
   * workaround, Back closes the app from every page of a later activity.
   *
   * Android creates a later activity in the same process in these cases, among
   * others:
   *
   * - The pilot reopens the app while the foreground service keeps the process
   *   alive.
   * - The pilot changes the system font size.
   *
   * The callback is enabled only while the webview can go back. At other times,
   * Android handles Back. An enabled callback would prevent the system animation
   * that previews the home screen.
   *
   * The workaround becomes unnecessary when Tauri handles Back in every
   * activity. `MainActivityTest` covers this behavior.
   */
  private val backCallback =
    object : OnBackPressedCallback(false) {
      override fun handleOnBackPressed() {
        webView?.goBack()
      }
    }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    onBackPressedDispatcher.addCallback(this, backCallback)
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    this.webView = webView
    webView.addJavascriptInterface(safeAreaBridge, "__updraftSafeArea")
    if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
      WebViewCompat.addDocumentStartJavaScript(webView, SAFE_AREA_JAVASCRIPT, setOf("*"))
    }

    ViewCompat.setOnApplyWindowInsetsListener(webView) { _, windowInsets ->
      val insets =
        windowInsets.getInsets(
          WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout(),
        )
      // The webview ends above the on-screen keyboard. The page can then scroll
      // the focused field into view.
      val keyboardHeight = windowInsets.getInsets(WindowInsetsCompat.Type.ime()).bottom
      webView.updateLayoutParams<ViewGroup.MarginLayoutParams> { bottomMargin = keyboardHeight }
      val density = resources.displayMetrics.density
      safeAreaBridge.insets =
        SafeAreaInsets(
          top = insets.top / density,
          right = insets.right / density,
          bottom = (insets.bottom - keyboardHeight).coerceAtLeast(0) / density,
          left = insets.left / density,
        )
      applySafeAreaInsets()
      windowInsets
    }
    ViewCompat.requestApplyInsets(webView)
  }

  override fun onWebViewHistoryChanged(webView: WebView) {
    super.onWebViewHistoryChanged(webView)
    backCallback.isEnabled = webView.canGoBack()
  }

  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    if (hasFocus) applySafeAreaInsets()
  }

  /**
   * Destroys the webview together with the activity.
   *
   * This is a workaround for wry 0.58, which never destroys a webview. Wry
   * registers a message listener on each webview to receive IPC messages. This
   * listener keeps the webview in memory, and only [WebView.destroy] removes it.
   * Without this workaround, each destroyed activity stays in memory with its
   * webview and its page. The foreground service can keep the process alive for
   * a whole flight, so these activities add up.
   *
   * The first activity of the process stays in memory even with this workaround,
   * because Tauri's plugins keep a reference to it. Its page does not.
   *
   * The workaround becomes unnecessary when wry destroys the webview of a
   * destroyed activity. [Tauri issue 16668](https://github.com/tauri-apps/tauri/issues/16668)
   * tracks this. To test a wry update, remove this method and run
   * `MainActivityTest`, which covers this behavior.
   */
  override fun onDestroy() {
    super.onDestroy()
    webView?.let {
      // Android requires that a webview leaves the view hierarchy first.
      (it.parent as? ViewGroup)?.removeView(it)
      it.destroy()
    }
    webView = null
  }

  private fun applySafeAreaInsets() {
    webView?.evaluateJavascript("window.__updraftApplySafeArea?.()", null)
  }

  private companion object {
    val SAFE_AREA_JAVASCRIPT =
      """
      window.__updraftApplySafeArea = () => {
        const root = document.documentElement
        if (!root) return
        root.style.setProperty('--safe-area-top', `${'$'}{window.__updraftSafeArea.top()}px`)
        root.style.setProperty('--safe-area-right', `${'$'}{window.__updraftSafeArea.right()}px`)
        root.style.setProperty('--safe-area-bottom', `${'$'}{window.__updraftSafeArea.bottom()}px`)
        root.style.setProperty('--safe-area-left', `${'$'}{window.__updraftSafeArea.left()}px`)
      }
      window.__updraftApplySafeArea()
      """.trimIndent()
  }
}

private data class SafeAreaInsets(
  val top: Float = 0f,
  val right: Float = 0f,
  val bottom: Float = 0f,
  val left: Float = 0f,
)

private class SafeAreaBridge {
  @Volatile var insets = SafeAreaInsets()

  @JavascriptInterface fun top() = insets.top

  @JavascriptInterface fun right() = insets.right

  @JavascriptInterface fun bottom() = insets.bottom

  @JavascriptInterface fun left() = insets.left
}
