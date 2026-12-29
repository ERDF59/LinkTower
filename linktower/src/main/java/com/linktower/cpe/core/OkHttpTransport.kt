package com.linktower.cpe.core

import okhttp3.ConnectionPool
import okhttp3.Cookie
import okhttp3.CookieJar
import okhttp3.Dispatcher
import okhttp3.HttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.MediaType.Companion.toMediaTypeOrNull
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONObject
import java.net.Proxy
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit

/**
 * Pooled OkHttp transport called directly from Rust (`liblinktower_core.so`) via JNI.
 * Keeps Android's native CA store, HTTP/2, IPv6, and connection pooling with zero C-TLS bloat.
 */
class OkHttpTransport {
    private val cookieStore = ConcurrentHashMap<String, ConcurrentHashMap<String, Cookie>>()
    private val cookieJar = object : CookieJar {
        override fun saveFromResponse(url: HttpUrl, cookies: List<Cookie>) {
            val hostMap = cookieStore.getOrPut(url.host) { ConcurrentHashMap() }
            val now = System.currentTimeMillis()
            for (cookie in cookies) {
                if (cookie.expiresAt <= now) {
                    hostMap.remove(cookie.name)
                } else {
                    hostMap[cookie.name] = cookie
                }
            }
        }

        override fun loadForRequest(url: HttpUrl): List<Cookie> {
            val hostMap = cookieStore[url.host] ?: return emptyList()
            val now = System.currentTimeMillis()
            val valid = ArrayList<Cookie>(hostMap.size)
            val iter = hostMap.entries.iterator()
            while (iter.hasNext()) {
                val entry = iter.next()
                val cookie = entry.value
                if (cookie.expiresAt <= now) {
                    iter.remove()
                } else if (cookie.matches(url)) {
                    valid.add(cookie)
                }
            }
            return valid
        }
    }

    private val baseClient = OkHttpClient.Builder()
        .proxy(Proxy.NO_PROXY)
        .dispatcher(Dispatcher().apply {
            maxRequests = 32
            maxRequestsPerHost = 12
        })
        .connectionPool(ConnectionPool(8, 30, TimeUnit.SECONDS))
        .cookieJar(cookieJar)
        .followRedirects(false)
        .followSslRedirects(false)
        .retryOnConnectionFailure(false)
        .connectTimeout(6, TimeUnit.SECONDS)
        .readTimeout(12, TimeUnit.SECONDS)
        .writeTimeout(12, TimeUnit.SECONDS)
        .build()

    private val clientCache = ConcurrentHashMap<Long, OkHttpClient>()

    private fun clientFor(timeoutMs: Long): OkHttpClient {
        val clamped = timeoutMs.coerceIn(2_000L, 60_000L)
        return clientCache.getOrPut(clamped) {
            baseClient.newBuilder()
                .connectTimeout(minOf(clamped, 8_000L), TimeUnit.MILLISECONDS)
                .readTimeout(clamped, TimeUnit.MILLISECONDS)
                .writeTimeout(clamped, TimeUnit.MILLISECONDS)
                .build()
        }
    }

    fun clearCookies() {
        cookieStore.clear()
    }

    @Suppress("unused")
    fun execute(
        method: String,
        url: String,
        contentType: String,
        body: String,
        timeoutMs: Long
    ): String {
        return try {
            val builder = Request.Builder()
                .url(url)
                .header("Accept", "application/json, text/plain, */*")
            if (url.contains("/cgi-bin/luci/") || url.contains("/ubus/")) {
                url.toHttpUrlOrNull()?.let { u ->
                    val defaultPort = (u.scheme == "http" && u.port == 80) || (u.scheme == "https" && u.port == 443)
                    val hostPart = if (u.host.contains(":")) "[${u.host}]" else u.host
                    val origin = "${u.scheme}://$hostPart" + if (defaultPort) "" else ":${u.port}"
                    builder.header("Referer", "$origin/cgi-bin/luci/admin/modem/cmodem")
                }
            } else if (
                url.contains("/fh_api/") ||
                url.contains("/api/tmp/FH") ||
                url.contains("/api/sign/") ||
                url.contains("/tmp/FH") ||
                url.contains("/sign/DO_WEB_LOGIN")
            ) {
                url.toHttpUrlOrNull()?.let { u ->
                    val defaultPort = (u.scheme == "http" && u.port == 80) || (u.scheme == "https" && u.port == 443)
                    val hostPart = if (u.host.contains(":")) "[${u.host}]" else u.host
                    val origin = "${u.scheme}://$hostPart" + if (defaultPort) "" else ":${u.port}"
                    builder.header("X-Requested-With", "XMLHttpRequest")
                    builder.header("Referer", if (url.contains("DO_WEB_LOGIN")) "$origin/login.html" else "$origin/main.html")
                }
            }
            val upper = method.uppercase()
            if (upper == "GET" || upper == "HEAD") {
                builder.method(upper, null)
            } else {
                val media = (if (contentType.isBlank()) "application/json;charset=UTF-8" else contentType).toMediaTypeOrNull()
                builder.method(upper, body.toRequestBody(media))
            }
            clientFor(timeoutMs).newCall(builder.build()).execute().use { resp ->
                val text = resp.body.string()
                JSONObject()
                    .put("status", resp.code)
                    .put("body", text)
                    .toString()
            }
        } catch (e: Exception) {
            JSONObject()
                .put("status", 0)
                .put("error", e.message ?: e.javaClass.simpleName)
                .toString()
        }
    }
}
