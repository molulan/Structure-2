package dev.dioxus.main

import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback

// Used by Dioxus's Logger. Must be the id of the app, and change with it: Dioxus
// copies this file as it is, and the build fails if they differ.
typealias BuildConfig = com.example.Structure2.BuildConfig

/**
 * Dioxus's default activity, and lets the page handle Back. `shared/back.rs` is
 * the other side of it.
 */
class MainActivity : WryActivity() {
    override fun onWebViewCreate(webView: WebView) {
        val back = object : OnBackPressedCallback(false) {
            override fun handleOnBackPressed() {
                webView.evaluateJavascript("window.onAndroidBack?.()", null)
            }
        }
        onBackPressedDispatcher.addCallback(this, back)
        webView.addJavascriptInterface(BackInterface(back), "androidBack")
    }

    /** `androidBack` in the page. */
    private inner class BackInterface(private val back: OnBackPressedCallback) {
        /** While true, Back calls `onAndroidBack` instead of leaving the app. */
        @JavascriptInterface
        fun setHandled(handled: Boolean) = runOnUiThread { back.isEnabled = handled }
    }
}
