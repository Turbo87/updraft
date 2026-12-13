package aero.updraft

import android.Manifest
import android.net.Uri
import android.os.SystemClock
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.webkit.WebView
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.rule.GrantPermissionRule
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class MainActivityTest {
  @get:Rule
  val startupPermissions: GrantPermissionRule =
    GrantPermissionRule.grant(
      Manifest.permission.ACCESS_FINE_LOCATION,
      Manifest.permission.ACCESS_COARSE_LOCATION,
      Manifest.permission.BLUETOOTH_CONNECT,
      Manifest.permission.POST_NOTIFICATIONS,
    )

  @Test
  fun visibleActivityKeepsScreenAwakeAfterRecreation() {
    ActivityScenario.launch(MainActivity::class.java).use { scenario ->
      scenario.onActivity(::assertKeepsScreenAwake)
      scenario.recreate()
      scenario.onActivity(::assertKeepsScreenAwake)
    }
  }

  @Test
  fun backAfterRecreationReturnsToPreviousPage() {
    ActivityScenario.launch(MainActivity::class.java).use { scenario ->
      awaitPage(scenario, "/")
      scenario.recreate()
      awaitPage(scenario, "/")

      // A scripted navigation would not do. Chromium skips history entries that
      // a page adds without a user gesture.
      scenario.onActivity { activity ->
        val webView = checkNotNull(findWebView(activity.window.decorView))
        webView.loadUrl("http://tauri.localhost/menu")
      }
      awaitPage(scenario, "/menu")

      scenario.onActivity { activity -> activity.onBackPressedDispatcher.onBackPressed() }
      awaitPage(scenario, "/")
    }
  }

  @Test
  fun recreationDestroysPreviousWebView() {
    ActivityScenario.launch(MainActivity::class.java).use { scenario ->
      awaitPage(scenario, "/")
      var previous: WebView? = null
      scenario.onActivity { activity -> previous = findWebView(activity.window.decorView) }
      scenario.recreate()

      // A destroyed webview has no URL.
      scenario.onActivity { assertNull(previous!!.url) }
    }
  }

  @Test
  fun webViewEndsAboveKeyboard() {
    ActivityScenario.launch(MainActivity::class.java).use { scenario ->
      scenario.onActivity { activity ->
        val webView = checkNotNull(findWebView(activity.window.decorView))
        assertEquals(600, bottomMarginWithKeyboard(webView, height = 600))
        assertEquals(0, bottomMarginWithKeyboard(webView, height = 0))
      }
    }
  }

  private fun bottomMarginWithKeyboard(webView: WebView, height: Int): Int {
    val insets =
      WindowInsetsCompat.Builder()
        .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, height))
        .build()
    ViewCompat.dispatchApplyWindowInsets(webView, insets)
    return (webView.layoutParams as ViewGroup.MarginLayoutParams).bottomMargin
  }

  private fun awaitPage(scenario: ActivityScenario<MainActivity>, path: String) {
    val deadline = SystemClock.uptimeMillis() + PAGE_TIMEOUT_MILLIS
    var current: String? = null
    while (SystemClock.uptimeMillis() < deadline) {
      scenario.onActivity { activity ->
        val webView = findWebView(activity.window.decorView)
        current = webView?.takeIf { it.progress == 100 }?.url?.let { Uri.parse(it).path }
      }
      if (current == path) return
      SystemClock.sleep(100)
    }
    assertEquals(path, current)
  }

  private fun findWebView(view: View): WebView? =
    when (view) {
      is WebView -> view
      is ViewGroup ->
        (0 until view.childCount).firstNotNullOfOrNull { findWebView(view.getChildAt(it)) }
      else -> null
    }

  private fun assertKeepsScreenAwake(activity: MainActivity) {
    val keepScreenOn = WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
    assertEquals(keepScreenOn, activity.window.attributes.flags and keepScreenOn)
  }

  private companion object {
    const val PAGE_TIMEOUT_MILLIS = 30_000L
  }
}
