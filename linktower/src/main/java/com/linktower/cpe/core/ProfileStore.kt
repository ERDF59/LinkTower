package com.linktower.cpe.core

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Android Keystore (AES/GCM/NoPadding) encrypted storage for router credentials
 * plus non-sensitive UI preferences (theme mode, dynamic color, refresh interval, quota).
 */
class ProfileStore(context: Context) {
    private val prefs = context.getSharedPreferences("linktower_prefs", Context.MODE_PRIVATE)
    private val alias = "linktower_profiles_aes_gcm_v1"

    private fun getOrCreateKey(): SecretKey {
        val ks = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (ks.getKey(alias, null) as? SecretKey)?.let { return it }
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        gen.init(
            KeyGenParameterSpec.Builder(
                alias,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build()
        )
        return gen.generateKey()
    }

    private fun encrypt(plain: String): String {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, getOrCreateKey())
        val ct = cipher.doFinal(plain.toByteArray(Charsets.UTF_8))
        val ivB64 = Base64.encodeToString(cipher.iv, Base64.NO_WRAP)
        val ctB64 = Base64.encodeToString(ct, Base64.NO_WRAP)
        return "$ivB64:$ctB64"
    }

    private fun decrypt(encoded: String): String? {
        return try {
            val parts = encoded.split(':')
            if (parts.size != 2) return null
            val iv = Base64.decode(parts[0], Base64.NO_WRAP)
            val ct = Base64.decode(parts[1], Base64.NO_WRAP)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, getOrCreateKey(), GCMParameterSpec(128, iv))
            String(cipher.doFinal(ct), Charsets.UTF_8)
        } catch (_: Exception) {
            null
        }
    }

    fun loadProfiles(): List<RouterProfile> {
        val raw = prefs.getString("profiles_enc", null) ?: return emptyList()
        val json = decrypt(raw) ?: return emptyList()
        return try {
            val arr = JSONArray(json)
            List(arr.length()) { i ->
                val o = arr.getJSONObject(i)
                RouterProfile(
                    id = o.optString("id"),
                    name = o.optString("name"),
                    host = o.optString("host"),
                    username = o.optString("username"),
                    password = o.optString("password"),
                    family = o.optString("family"),
                )
            }
        } catch (_: Exception) {
            emptyList()
        }
    }

    fun saveProfiles(profiles: List<RouterProfile>, activeId: String?) {
        val arr = JSONArray()
        for (p in profiles) {
            arr.put(
                JSONObject()
                    .put("id", p.id)
                    .put("name", p.name)
                    .put("host", p.host)
                    .put("username", p.username)
                    .put("password", p.password)
                    .put("family", p.family)
            )
        }
        prefs.edit()
            .putString("profiles_enc", encrypt(arr.toString()))
            .putString("active_profile_id", activeId)
            .apply()
    }

    fun activeProfileId(): String? = prefs.getString("active_profile_id", null)

    var themeMode: ThemeMode
        get() = ThemeMode.fromKey(prefs.getString("theme_mode", ThemeMode.SYSTEM.key))
        set(value) = prefs.edit().putString("theme_mode", value.key).apply()

    var dynamicColor: Boolean
        get() = prefs.getBoolean("dynamic_color", true)
        set(value) = prefs.edit().putBoolean("dynamic_color", value).apply()

    var refreshSeconds: Int
        get() = prefs.getInt("refresh_sec", 5)
        set(value) = prefs.edit().putInt("refresh_sec", value).apply()

    fun loadQuota(): QuotaConfig = QuotaConfig(
        limitGb = prefs.getFloat("quota_gb", 0f).toDouble(),
        warnPct = prefs.getInt("quota_warn", 80).coerceIn(1, 100),
    )

    fun saveQuota(config: QuotaConfig) {
        prefs.edit()
            .putFloat("quota_gb", config.limitGb.toFloat())
            .putInt("quota_warn", config.warnPct.coerceIn(1, 100))
            .apply()
    }

    fun loadAir6RfPower(profileId: String): Air6RfPowerPref {
        if (profileId.isBlank()) return Air6RfPowerPref()
        val key = "air6_rf_$profileId"
        val raw = prefs.getString(key, null) ?: return Air6RfPowerPref()
        return try {
            val o = JSONObject(raw)
            Air6RfPowerPref(
                rat = o.optString("rat", "nr").ifBlank { "nr" },
                power = o.optInt("power", 26).coerceIn(0, 29),
                enabled = o.optBoolean("enabled", false),
            )
        } catch (_: Exception) {
            Air6RfPowerPref()
        }
    }

    fun saveAir6RfPower(profileId: String, pref: Air6RfPowerPref) {
        if (profileId.isBlank()) return
        val o = JSONObject()
            .put("rat", pref.rat)
            .put("power", pref.power.coerceIn(0, 29))
            .put("enabled", pref.enabled)
        prefs.edit().putString("air6_rf_$profileId", o.toString()).apply()
    }
}
