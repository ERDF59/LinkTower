package com.linktower.cpe.core

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

enum class NavTab(val label: String) {
    DASHBOARD("看板"),
    RADIO("射频"),
    CONNECT("连接"),
    SMS("短信"),
    DEVICE("设备"),
}

data class UiState(
    val connected: Boolean = false,
    val connecting: Boolean = false,
    val showLogin: Boolean = true,
    val loginError: String? = null,
    val activeTab: NavTab = NavTab.DASHBOARD,
    val profiles: List<RouterProfile> = emptyList(),
    val activeProfile: RouterProfile? = null,
    val deviceLabel: String = "",
    val snapshot: DeviceSnapshot = DeviceSnapshot(),
    val speed: SpeedSnapshot = SpeedSnapshot(),
    val radio: RadioControlState = RadioControlState(),
    val scannedCells: List<CellInfo> = emptyList(),
    val scanning: Boolean = false,
    val wifiBands: List<WifiBandInfo> = emptyList(),
    val clients: List<ClientDevice> = emptyList(),
    val smsBox: SmsBoxData = SmsBoxData(),
    val esim: EsimState = EsimState(),
    val networkConfig: NetworkConfigState = NetworkConfigState(),
    val air6Tools: Air6CmodemState = Air6CmodemState(),
    val air6RfPower: Air6RfPowerPref = Air6RfPowerPref(),
    val air6BandRolesSupported: Boolean = false,
    val air6BandRoles: List<Air6BandRole> = emptyList(),
    val air6BandRolesLoading: Boolean = false,
    val pingOutput: String = "",
    val pingRunning: Boolean = false,
    val restartSchedule: RestartSchedule = RestartSchedule(),
    val fota: FotaState? = null,
    val atOutput: String = "",
    val atRunning: Boolean = false,
    val busyAction: Boolean = false,
    val refreshing: Boolean = false,
    val toast: String? = null,
    val themeMode: ThemeMode = ThemeMode.SYSTEM,
    val dynamicColor: Boolean = true,
    val refreshSeconds: Int = 5,
    val quota: QuotaConfig = QuotaConfig(),
    val coreVersion: String = "",
)

class LinkTowerViewModel(application: Application) : AndroidViewModel(application) {
    private val store = ProfileStore(application)
    private val transport = OkHttpTransport()
    private val engineMutex = Mutex()

    @Volatile
    private var sessionHandle: Long = 0L

    @Volatile
    private var inForeground: Boolean = true

    private var pollJob: Job? = null
    private var speedJob: Job? = null
    private var pingJob: Job? = null
    private var authRejected = false

    private val _state = MutableStateFlow(
        UiState(
            profiles = store.loadProfiles(),
            themeMode = store.themeMode,
            dynamicColor = store.dynamicColor,
            refreshSeconds = store.refreshSeconds,
            quota = store.loadQuota(),
            coreVersion = runCatching { LinkTowerNative.nativeVersion() }.getOrDefault("2.0.0"),
        )
    )
    val state: StateFlow<UiState> = _state.asStateFlow()

    init {
        val profiles = _state.value.profiles
        val activeId = store.activeProfileId()
        val initial = profiles.firstOrNull { it.id == activeId } ?: profiles.firstOrNull()
        if (initial != null) {
            _state.update { it.copy(activeProfile = initial, showLogin = false, connecting = true) }
            connect(initial, saveProfile = false, isAuto = true)
        }
    }

    fun setForeground(foreground: Boolean) {
        inForeground = foreground
        if (foreground && _state.value.connected) {
            startPolling()
        } else {
            stopPolling()
        }
    }

    fun selectTab(tab: NavTab) {
        _state.update { it.copy(activeTab = tab) }
        if (!_state.value.connected) return
        when (tab) {
            NavTab.RADIO -> {
                refreshRadioControls()
                if (_state.value.snapshot.family == "zlt") refreshNetworkConfig()
                if (_state.value.snapshot.family == "air6") refreshAir6Tools()
            }
            NavTab.CONNECT -> {
                refreshWifi()
                refreshClients()
                if (_state.value.snapshot.family == "zlt") {
                    refreshEsim()
                    refreshNetworkConfig()
                }
            }
            NavTab.SMS -> {
                refreshSms()
                if (_state.value.snapshot.family == "air6") refreshAir6Tools()
            }
            NavTab.DEVICE -> {
                if (_state.value.snapshot.family == "zlt") refreshRestartSchedule()
                if (_state.value.snapshot.family == "air6") refreshAir6Tools()
            }
            NavTab.DASHBOARD -> Unit
        }
    }

    fun clearToast() {
        _state.update { it.copy(toast = null) }
    }

    fun showToast(msg: String) {
        _state.update { it.copy(toast = msg) }
    }

    fun openLogin(open: Boolean) {
        _state.update { it.copy(showLogin = open, loginError = null) }
    }

    fun setThemeMode(mode: ThemeMode) {
        store.themeMode = mode
        _state.update { it.copy(themeMode = mode) }
    }

    fun setDynamicColor(enabled: Boolean) {
        store.dynamicColor = enabled
        _state.update { it.copy(dynamicColor = enabled) }
    }

    fun setRefreshSeconds(sec: Int) {
        store.refreshSeconds = sec
        _state.update { it.copy(refreshSeconds = sec) }
        if (_state.value.connected && inForeground) startPolling()
    }

    fun saveQuota(config: QuotaConfig) {
        store.saveQuota(config)
        _state.update { it.copy(quota = config, toast = if (config.limitGb > 0) "已设置 ${config.limitGb.toInt()} GB 月流量预警" else "已关闭月流量预警") }
    }

    fun connectWithCredentials(
        name: String,
        host: String,
        username: String,
        password: String,
        preferredFamily: String = "",
    ) {
        val cleanHost = host.trim().ifEmpty { "192.168.0.1" }
        val cleanUser = username.trim().ifEmpty { "root" }
        val existing = _state.value.profiles.firstOrNull {
            it.host.trimEnd('/') == cleanHost.trimEnd('/') && it.username == cleanUser
        }
        val profile = RouterProfile(
            id = existing?.id ?: UUID.randomUUID().toString(),
            name = name.trim().ifEmpty { existing?.name ?: cleanHost },
            host = cleanHost,
            username = cleanUser,
            password = password.ifEmpty { existing?.password ?: "" },
            family = preferredFamily.ifEmpty { existing?.family ?: "" },
        )
        if (profile.password.isEmpty()) {
            _state.update { it.copy(loginError = "请输入管理密码") }
            return
        }
        authRejected = false
        connect(profile, saveProfile = true, isAuto = false)
    }

    fun switchProfile(profile: RouterProfile) {
        authRejected = false
        connect(profile, saveProfile = true, isAuto = false)
    }

    fun deleteProfile(id: String) {
        val next = _state.value.profiles.filterNot { it.id == id }
        val nextActive = _state.value.activeProfile?.takeIf { it.id != id }?.id
        store.saveProfiles(next, nextActive)
        _state.update { it.copy(profiles = next, toast = "已删除设备配置") }
    }

    private fun connect(profile: RouterProfile, saveProfile: Boolean, isAuto: Boolean) {
        viewModelScope.launch {
            _state.update { it.copy(connecting = true, loginError = null) }
            stopPolling()
            val result = withContext(Dispatchers.IO) {
                engineMutex.withLock {
                    if (sessionHandle != 0L) {
                        LinkTowerNative.nativeDisconnect(sessionHandle)
                        sessionHandle = 0L
                    }
                    transport.clearCookies()
                    val raw = LinkTowerNative.nativeConnect(
                        transport,
                        profile.host,
                        profile.username,
                        profile.password,
                        profile.family,
                    )
                    LinkTowerNative.parseConnect(raw)
                }
            }
            if (result.ok && result.snapshot != null) {
                sessionHandle = result.handle
                authRejected = false
                val updatedProfile = profile.copy(family = result.family)
                val updatedProfiles = if (saveProfile || _state.value.profiles.any { it.id == updatedProfile.id }) {
                    val list = _state.value.profiles.toMutableList()
                    val idx = list.indexOfFirst { it.id == updatedProfile.id }
                    if (idx >= 0) list[idx] = updatedProfile else list.add(updatedProfile)
                    store.saveProfiles(list, updatedProfile.id)
                    list
                } else {
                    _state.value.profiles
                }
                _state.update {
                    it.copy(
                        connected = true,
                        connecting = false,
                        showLogin = false,
                        loginError = null,
                        profiles = updatedProfiles,
                        activeProfile = updatedProfile,
                        deviceLabel = result.label,
                        snapshot = result.snapshot,
                        radio = RadioControlState(),
                        wifiBands = emptyList(),
                        clients = emptyList(),
                        smsBox = SmsBoxData(),
                        esim = EsimState(),
                        networkConfig = NetworkConfigState(),
                        air6Tools = Air6CmodemState(),
                        air6RfPower = store.loadAir6RfPower(updatedProfile.id),
                        air6BandRolesSupported = false,
                        air6BandRoles = emptyList(),
                        air6BandRolesLoading = false,
                        scannedCells = emptyList(),
                        atOutput = "",
                        pingOutput = "",
                        fota = null,
                        restartSchedule = RestartSchedule(),
                        speed = SpeedSnapshot(
                            downKbps = result.snapshot.traffic.downKbps,
                            upKbps = result.snapshot.traffic.upKbps,
                            downMbps = result.snapshot.traffic.downKbps * 8.0 / 1000.0,
                            upMbps = result.snapshot.traffic.upKbps * 8.0 / 1000.0,
                        ),
                        toast = if (isAuto) null else "已连接 ${result.label}",
                    )
                }
                if (inForeground) startPolling()
                // Pre-load secondary tabs quietly for instant tab switching.
                when (result.family) {
                    "zlt" -> {
                        refreshWifi()
                        refreshSms()
                        refreshNetworkConfig()
                    }
                    "air6" -> {
                        refreshWifi()
                        refreshClients()
                        refreshSms()
                        refreshRadioControls()
                        refreshAir6Tools()
                    }
                    "fiberhome" -> {
                        refreshWifi()
                        refreshClients()
                        refreshSms()
                    }
                }
            } else {
                if (result.errorCode == "AUTH_REJECTED") authRejected = true
                _state.update {
                    it.copy(
                        connected = false,
                        connecting = false,
                        showLogin = true,
                        loginError = result.message.ifEmpty { "连接失败，请检查地址与账号密码" },
                    )
                }
            }
        }
    }

    fun disconnect() {
        stopPolling()
        val handle = sessionHandle
        sessionHandle = 0L
        viewModelScope.launch(Dispatchers.IO) {
            engineMutex.withLock {
                if (handle != 0L) LinkTowerNative.nativeDisconnect(handle)
                transport.clearCookies()
            }
        }
        _state.update {
            it.copy(
                connected = false,
                showLogin = true,
                loginError = null,
                radio = RadioControlState(),
                wifiBands = emptyList(),
                clients = emptyList(),
                smsBox = SmsBoxData(),
                esim = EsimState(),
                networkConfig = NetworkConfigState(),
                air6Tools = Air6CmodemState(),
                air6RfPower = Air6RfPowerPref(),
                air6BandRolesSupported = false,
                air6BandRoles = emptyList(),
                air6BandRolesLoading = false,
                scannedCells = emptyList(),
                atOutput = "",
                pingOutput = "",
                fota = null,
                restartSchedule = RestartSchedule(),
            )
        }
    }

    fun refreshNow(forceFull: Boolean = true) {
        if (sessionHandle == 0L) return
        viewModelScope.launch {
            _state.update { it.copy(refreshing = true) }
            val env = withContext(Dispatchers.IO) {
                engineMutex.withLock {
                    if (sessionHandle == 0L) return@withLock null
                    runCatching {
                        val raw = LinkTowerNative.nativeSample(sessionHandle, transport, forceFull)
                        JSONObject(raw)
                    }.getOrNull()
                }
            }
            if (env == null) {
                _state.update { it.copy(refreshing = false) }
                return@launch
            }
            if (env.optBoolean("ok")) {
                val snap = LinkTowerNative.parseSnapshot(env.getJSONObject("data"))
                _state.update {
                    it.copy(
                        refreshing = false,
                        snapshot = snap,
                        speed = SpeedSnapshot(
                            downKbps = snap.traffic.downKbps,
                            upKbps = snap.traffic.upKbps,
                            downMbps = snap.traffic.downKbps * 8.0 / 1000.0,
                            upMbps = snap.traffic.upKbps * 8.0 / 1000.0,
                        ),
                    )
                }
            } else {
                _state.update { it.copy(refreshing = false) }
                handleSessionError(env.optString("errorCode"))
            }
        }
    }

    private fun handleSessionError(code: String) {
        if (code == "SESSION_EXPIRED" && !authRejected) {
            val profile = _state.value.activeProfile ?: return
            connect(profile, saveProfile = false, isAuto = true)
        }
    }

    private fun startPolling() {
        stopPolling()
        val sec = _state.value.refreshSeconds
        if (sec > 0) {
            pollJob = viewModelScope.launch {
                while (isActive && inForeground && sessionHandle != 0L) {
                    delay(sec * 1000L)
                    if (inForeground && sessionHandle != 0L) {
                        refreshNow(forceFull = false)
                    }
                }
            }
        }
        speedJob = viewModelScope.launch {
            while (isActive && inForeground && sessionHandle != 0L) {
                delay(1_200L)
                if (inForeground && _state.value.activeTab == NavTab.DASHBOARD && sessionHandle != 0L) {
                    val sp = withContext(Dispatchers.IO) {
                        engineMutex.withLock {
                            if (sessionHandle == 0L) return@withLock null
                            runCatching {
                                val obj = JSONObject(LinkTowerNative.nativeSpeed(sessionHandle, transport))
                                if (obj.optBoolean("ok")) LinkTowerNative.parseSpeed(obj.getJSONObject("data")) else null
                            }.getOrNull()
                        }
                    }
                    if (sp != null) _state.update { it.copy(speed = sp) }
                }
            }
        }
    }

    private fun stopPolling() {
        pollJob?.cancel()
        speedJob?.cancel()
        pollJob = null
        speedJob = null
    }

    private suspend fun executeRaw(action: String, payload: JSONObject = JSONObject()): JSONObject? {
        return withContext(Dispatchers.IO) {
            engineMutex.withLock {
                if (sessionHandle == 0L) return@withLock null
                runCatching {
                    JSONObject(LinkTowerNative.nativeExecute(sessionHandle, transport, action, payload.toString()))
                }.getOrNull()
            }
        }
    }

    fun refreshRadioControls() {
        viewModelScope.launch {
            val env = executeRaw("radioControls") ?: return@launch
            if (env.optBoolean("ok")) {
                _state.update { it.copy(radio = LinkTowerNative.parseRadioControls(env.getJSONObject("data"))) }
            }
        }
    }

    fun applyRatMode(mode: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("setRat", JSONObject().put("ratMode", mode))
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "操作失败") }
            refreshRadioControls()
            refreshNow(false)
        }
    }

    fun applyBands(nrBands: List<Int>, lteBands: List<Int>, reset: Boolean) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val payload = JSONObject()
                .put("reset", reset)
                .put("nrBands", JSONArray(nrBands))
                .put("lteBands", JSONArray(lteBands))
            val env = executeRaw("setBands", payload)
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "操作失败") }
            refreshRadioControls()
            refreshNow(false)
        }
    }

    fun lockCell(rat: String, pci: String, arfcn: String, band: String = "") {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw(
                "lockCell",
                JSONObject()
                    .put("rat", rat)
                    .put("pci", pci)
                    .put("arfcn", arfcn)
                    .put("band", band),
            )
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "锁定失败") }
            refreshRadioControls()
            refreshNow(false)
        }
    }

    fun unlockCell() {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("unlockCell")
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "解锁失败") }
            refreshRadioControls()
            refreshNow(false)
        }
    }

    fun scanCells() {
        viewModelScope.launch {
            _state.update { it.copy(scanning = true) }
            val env = executeRaw("cellScan")
            if (env?.optBoolean("ok") == true) {
                val list = LinkTowerNative.parseCellList(env.optJSONArray("data"))
                _state.update { it.copy(scanning = false, scannedCells = list, toast = "扫描完成，发现 ${list.size} 个小区") }
            } else {
                _state.update { it.copy(scanning = false, toast = env?.optString("message") ?: "扫描失败") }
            }
        }
    }

    fun saveAntennaMode(mode: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("antennaSave", JSONObject().put("mode", mode))
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "天线设置失败") }
            if (env?.optBoolean("ok") == true) refreshRadioControls()
        }
    }

    fun refreshWifi() {
        viewModelScope.launch {
            val env = executeRaw("wifiList") ?: return@launch
            if (env.optBoolean("ok")) {
                _state.update { it.copy(wifiBands = LinkTowerNative.parseWifiList(env.optJSONArray("data"))) }
            }
        }
    }

    fun saveWifi(key: String, ssid: String, password: String, enabled: Boolean, hidden: Boolean) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val payload = JSONObject()
                .put("key", key)
                .put("ssid", ssid)
                .put("password", password)
                .put("enabled", enabled)
                .put("hidden", hidden)
            val env = executeRaw("wifiSave", payload)
            val updated = if (env?.optJSONArray("data") != null) LinkTowerNative.parseWifiList(env.optJSONArray("data")) else _state.value.wifiBands
            _state.update { it.copy(busyAction = false, wifiBands = updated, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun refreshClients() {
        viewModelScope.launch {
            val env = executeRaw("clients") ?: return@launch
            if (env.optBoolean("ok")) {
                _state.update { it.copy(clients = LinkTowerNative.parseClients(env.optJSONArray("data"))) }
            }
        }
    }

    fun refreshSms() {
        viewModelScope.launch {
            val env = executeRaw("smsList") ?: return@launch
            if (env.optBoolean("ok")) {
                val box = LinkTowerNative.parseSmsBox(env.getJSONObject("data"))
                _state.update { it.copy(smsBox = box) }
            }
        }
    }

    fun sendSms(to: String, body: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("smsSend", JSONObject().put("to", to).put("body", body))
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "发送失败") }
            if (env?.optBoolean("ok") == true) refreshSms()
        }
    }

    fun deleteSms(rawId: String, outgoing: Boolean) {
        viewModelScope.launch {
            val env = executeRaw("smsDelete", JSONObject().put("rawId", rawId).put("outgoing", outgoing))
            _state.update { it.copy(toast = env?.optString("message") ?: "删除失败") }
            if (env?.optBoolean("ok") == true) refreshSms()
        }
    }

    fun markSmsRead(messages: List<SmsMessage>) {
        val targets = messages.filter { it.unread }
        if (targets.isEmpty()) return
        viewModelScope.launch {
            val rawIds = JSONArray(targets.map { it.rawId }.filter { it.isNotBlank() })
            val readKeys = JSONArray(targets.map { it.readKey }.filter { it.isNotBlank() })
            val env = executeRaw(
                "smsRead",
                JSONObject().put("rawIds", rawIds).put("readKeys", readKeys),
            )
            if (env?.optBoolean("ok") == true) {
                val readIds = targets.map { it.id }.toSet()
                _state.update { st ->
                    val nextInbox = st.smsBox.inbox.map { if (it.id in readIds) it.copy(unread = false) else it }
                    st.copy(
                        smsBox = st.smsBox.copy(inbox = nextInbox, unread = nextInbox.count { it.unread }),
                        toast = env.optString("message").ifBlank { "已标记为已读" },
                    )
                }
                refreshSms()
            } else {
                _state.update { it.copy(toast = env?.optString("message")?.ifBlank { "标记已读失败" } ?: "标记已读失败") }
            }
        }
    }

    fun refreshEsim() {
        viewModelScope.launch {
            val env = executeRaw("esimRead") ?: return@launch
            if (env.optBoolean("ok")) {
                _state.update { it.copy(esim = LinkTowerNative.parseEsim(env.getJSONObject("data"))) }
            }
        }
    }

    fun switchSimSlot(cardType: String, autoSwitch: Boolean) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("simSwitch", JSONObject().put("cardType", cardType).put("autoSwitch", autoSwitch))
            val esim = env?.optJSONObject("data")?.let(LinkTowerNative::parseEsim) ?: _state.value.esim
            _state.update { it.copy(busyAction = false, esim = esim, toast = env?.optString("message") ?: "切换失败") }
        }
    }

    fun switchEsimProfile(iccid: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("esimSwitch", JSONObject().put("iccid", iccid))
            val esim = env?.optJSONObject("data")?.let(LinkTowerNative::parseEsim) ?: _state.value.esim
            _state.update { it.copy(busyAction = false, esim = esim, toast = env?.optString("message") ?: "切换失败") }
        }
    }

    fun saveEsimUrl(url: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("esimUrlSave", JSONObject().put("esimUrl", url))
            val esim = env?.optJSONObject("data")?.let(LinkTowerNative::parseEsim) ?: _state.value.esim
            _state.update { it.copy(busyAction = false, esim = esim, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun downloadEsim() {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("esimDownload")
            val esim = env?.optJSONObject("data")?.let(LinkTowerNative::parseEsim) ?: _state.value.esim
            _state.update { it.copy(busyAction = false, esim = esim, toast = env?.optString("message") ?: "下载失败") }
        }
    }

    fun resetEsim() {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("esimReset")
            val esim = env?.optJSONObject("data")?.let(LinkTowerNative::parseEsim) ?: _state.value.esim
            _state.update { it.copy(busyAction = false, esim = esim, toast = env?.optString("message") ?: "重置失败") }
        }
    }

    fun refreshRestartSchedule() {
        viewModelScope.launch {
            val env = executeRaw("restartRead") ?: return@launch
            if (env.optBoolean("ok")) {
                _state.update { it.copy(restartSchedule = LinkTowerNative.parseRestart(env.getJSONObject("data"))) }
            }
        }
    }

    fun saveRestartSchedule(schedule: RestartSchedule) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val payload = JSONObject()
                .put("enabled", schedule.enabled)
                .put("mode", schedule.mode)
                .put("hour", schedule.hour)
                .put("minute", schedule.minute)
                .put("idleStart", schedule.idleStart)
                .put("idleEnd", schedule.idleEnd)
                .put("periodicHours", schedule.periodicHours)
                .put("weekDays", JSONArray(schedule.weekDays))
            val env = executeRaw("restartSave", payload)
            val updated = env?.optJSONObject("data")?.let(LinkTowerNative::parseRestart) ?: schedule
            _state.update { it.copy(busyAction = false, restartSchedule = updated, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun checkFota() {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("fotaCheck")
            val fota = env?.optJSONObject("data")?.let(LinkTowerNative::parseFota)
            _state.update { it.copy(busyAction = false, fota = fota, toast = fota?.message ?: env?.optString("message") ?: "检查失败") }
        }
    }

    fun sendAt(command: String) {
        val clean = command.trim()
        if (clean.isEmpty()) return
        viewModelScope.launch {
            _state.update { it.copy(atRunning = true, atOutput = "› $clean\n执行中…") }
            val env = executeRaw("at", JSONObject().put("command", clean))
            val out = if (env?.optBoolean("ok") == true) {
                "› $clean\n\n${env.optString("data").trim().ifEmpty { "OK" }}"
            } else {
                "› $clean\n\n失败：${env?.optString("message") ?: "AT 通道不可用"}"
            }
            _state.update { it.copy(atRunning = false, atOutput = out) }
        }
    }

    fun clearAtOutput() {
        _state.update { it.copy(atOutput = "") }
    }

    fun rebootDevice() {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("reboot")
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "重启指令已提交") }
        }
    }

    fun refreshNetworkConfig() {
        viewModelScope.launch {
            val env = executeRaw("networkConfig") ?: return@launch
            if (env.optBoolean("ok")) {
                env.optJSONObject("data")?.let { data ->
                    _state.update { it.copy(networkConfig = LinkTowerNative.parseNetworkConfig(data)) }
                }
            }
        }
    }

    fun setMobileNet(field: String, enabled: Boolean) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("setMobileNet", JSONObject().put("field", field).put("enabled", enabled))
            val nc = env?.optJSONObject("data")?.let(LinkTowerNative::parseNetworkConfig) ?: _state.value.networkConfig
            _state.update { it.copy(busyAction = false, networkConfig = nc, toast = env?.optString("message") ?: "设置失败") }
        }
    }

    fun redialNetwork() {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("redial")
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "重拨失败") }
            refreshNow(false)
        }
    }

    fun saveApnBase(pdpType: String, apnNat: Boolean, apnMtu: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw(
                "saveApnBase",
                JSONObject()
                    .put("pdpType", pdpType)
                    .put("apnNat", apnNat)
                    .put("apnMtu", apnMtu),
            )
            val nc = env?.optJSONObject("data")?.let(LinkTowerNative::parseNetworkConfig) ?: _state.value.networkConfig
            _state.update { it.copy(busyAction = false, networkConfig = nc, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun saveDhcp(
        lanIp: String,
        netMask: String,
        dhcpServer: Boolean,
        mainDns: String,
        viceDns: String,
        ipBegin: String,
        ipEnd: String,
        expireTime: String,
        ipv6Mode: String,
    ) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val payload = JSONObject()
                .put("lanIp", lanIp)
                .put("netMask", netMask)
                .put("dhcpServer", dhcpServer)
                .put("mainDns", mainDns)
                .put("viceDns", viceDns)
                .put("ipBegin", ipBegin)
                .put("ipEnd", ipEnd)
                .put("expireTime", expireTime)
                .put("ipv6Mode", ipv6Mode)
            val env = executeRaw("saveDhcp", payload)
            val nc = env?.optJSONObject("data")?.let(LinkTowerNative::parseNetworkConfig) ?: _state.value.networkConfig
            _state.update { it.copy(busyAction = false, networkConfig = nc, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun saveIpPassthrough(enabled: Boolean, mode: String, mac: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw(
                "saveIpPassthrough",
                JSONObject()
                    .put("enabled", enabled)
                    .put("mode", mode)
                    .put("mac", mac),
            )
            val nc = env?.optJSONObject("data")?.let(LinkTowerNative::parseNetworkConfig) ?: _state.value.networkConfig
            _state.update { it.copy(busyAction = false, networkConfig = nc, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun saveUpnp(enabled: Boolean) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("saveUpnp", JSONObject().put("enabled", enabled))
            val nc = env?.optJSONObject("data")?.let(LinkTowerNative::parseNetworkConfig) ?: _state.value.networkConfig
            _state.update { it.copy(busyAction = false, networkConfig = nc, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun saveDmz(enabled: Boolean, ip: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("saveDmz", JSONObject().put("enabled", enabled).put("ip", ip))
            val nc = env?.optJSONObject("data")?.let(LinkTowerNative::parseNetworkConfig) ?: _state.value.networkConfig
            _state.update { it.copy(busyAction = false, networkConfig = nc, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun saveRemoteWeb(httpPort: String, httpsPort: String) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw("saveRemoteWeb", JSONObject().put("httpPort", httpPort).put("httpsPort", httpsPort))
            val nc = env?.optJSONObject("data")?.let(LinkTowerNative::parseNetworkConfig) ?: _state.value.networkConfig
            _state.update { it.copy(busyAction = false, networkConfig = nc, toast = env?.optString("message") ?: "保存失败") }
        }
    }

    fun startPing(target: String, count: String) {
        val clean = target.trim()
        if (clean.isEmpty()) return
        pingJob?.cancel()
        pingJob = viewModelScope.launch {
            _state.update { it.copy(pingRunning = true, pingOutput = "正在 Ping $clean …") }
            val start = executeRaw("pingStart", JSONObject().put("target", clean).put("count", count.ifBlank { "4" }))
            if (start?.optBoolean("ok") != true) {
                _state.update { it.copy(pingRunning = false, pingOutput = start?.optString("message") ?: "启动 Ping 失败") }
                return@launch
            }
            for (i in 0 until 30) {
                delay(1_000L)
                if (!isActive || sessionHandle == 0L) break
                val poll = executeRaw("pingPoll") ?: continue
                if (!poll.optBoolean("ok")) continue
                val data = poll.optJSONObject("data") ?: continue
                val out = data.optString("output")
                val done = data.optBoolean("done")
                if (out.isNotBlank()) {
                    _state.update { it.copy(pingOutput = out) }
                }
                if (done) break
            }
            executeRaw("pingStop")
            _state.update { it.copy(pingRunning = false) }
        }
    }

    fun stopPing() {
        pingJob?.cancel()
        pingJob = null
        viewModelScope.launch {
            executeRaw("pingStop")
            _state.update { it.copy(pingRunning = false) }
        }
    }

    fun clearPing() {
        _state.update { it.copy(pingOutput = "") }
    }

    fun refreshAir6Tools() {
        viewModelScope.launch {
            val env = executeRaw("air6Tools") ?: return@launch
            if (env.optBoolean("ok")) {
                env.optJSONObject("data")?.let { d ->
                    _state.update { it.copy(air6Tools = LinkTowerNative.parseAir6Tools(d)) }
                }
            }
        }
    }

    private fun applyAir6ToolsAction(action: String, payload: JSONObject) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw(action, payload)
            val dataObj = env?.optJSONObject("data")
            val next = if (dataObj != null && dataObj.has("cfunMode")) {
                LinkTowerNative.parseAir6Tools(dataObj)
            } else {
                _state.value.air6Tools
            }
            _state.update { it.copy(busyAction = false, air6Tools = next, toast = env?.optString("message") ?: "操作失败") }
        }
    }

    fun setAir6Cfun(mode: String) = applyAir6ToolsAction("air6SetCfun", JSONObject().put("mode", mode))

    fun setAir6Usb(mode: String) = applyAir6ToolsAction("air6SetUsb", JSONObject().put("mode", mode))

    fun setAir6Imei(imei: String) = applyAir6ToolsAction("air6SetImei", JSONObject().put("imei", imei))

    fun setAir6RfPower(rat: String, power: Int, enabled: Boolean) {
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val env = executeRaw(
                "air6SetRfPower",
                JSONObject().put("rat", rat).put("power", power).put("enable", enabled),
            )
            val ok = env?.optBoolean("ok") == true
            val dataObj = env?.optJSONObject("data")
            val nextTools = if (dataObj != null && dataObj.has("cfunMode")) {
                LinkTowerNative.parseAir6Tools(dataObj)
            } else {
                _state.value.air6Tools
            }
            val nextPref = if (ok) {
                val pref = Air6RfPowerPref(rat = rat, power = power.coerceIn(0, 29), enabled = enabled)
                _state.value.activeProfile?.id?.let { store.saveAir6RfPower(it, pref) }
                pref
            } else {
                _state.value.air6RfPower
            }
            _state.update {
                it.copy(
                    busyAction = false,
                    air6Tools = nextTools,
                    air6RfPower = nextPref,
                    toast = env?.optString("message") ?: "操作失败",
                )
            }
        }
    }

    fun setAir6CaSwitch(rat: String, enabled: Boolean) = applyAir6ToolsAction(
        "air6SetCaSwitch",
        JSONObject().put("rat", rat).put("enabled", enabled),
    )

    fun setAir6CaCount(direction: String, count: Int) = applyAir6ToolsAction(
        "air6SetCaCount",
        JSONObject().put("direction", direction).put("count", count),
    )

    fun loadAir6BandRoles() {
        viewModelScope.launch {
            _state.update { it.copy(air6BandRolesLoading = true) }
            val env = executeRaw("air6ReadBandRoles")
            if (env?.optBoolean("ok") == true) {
                val data = env.optJSONObject("data")
                val (supported, list) = if (data != null) LinkTowerNative.parseAir6BandRoles(data) else (false to emptyList())
                _state.update {
                    it.copy(
                        air6BandRolesLoading = false,
                        air6BandRolesSupported = supported,
                        air6BandRoles = list,
                    )
                }
            } else {
                _state.update {
                    it.copy(
                        air6BandRolesLoading = false,
                        air6BandRolesSupported = false,
                        toast = env?.optString("message") ?: "读取 P/S 权限失败",
                    )
                }
            }
        }
    }

    fun applyAir6BandRoles(items: List<Pair<Air6BandRole, Int>>) {
        if (items.isEmpty()) return
        viewModelScope.launch {
            _state.update { it.copy(busyAction = true) }
            val arr = JSONArray()
            for ((role, newMask) in items) {
                arr.put(
                    JSONObject()
                        .put("rat", role.rat)
                        .put("band", role.band)
                        .put("mask", newMask)
                        .put("expected", role.mask),
                )
            }
            val env = executeRaw("air6ApplyBandRoles", JSONObject().put("items", arr))
            _state.update { it.copy(busyAction = false, toast = env?.optString("message") ?: "P/S 权限应用失败") }
            if (env?.optBoolean("ok") == true) {
                loadAir6BandRoles()
                refreshNow(false)
            }
        }
    }

    fun setAir6Failover(kind: String, enabled: Boolean, timeout: Int) = applyAir6ToolsAction(
        "air6SetFailover",
        JSONObject().put("kind", kind).put("enabled", enabled).put("timeout", timeout),
    )

    fun toggleAir6Task(id: String, enabled: Boolean) = applyAir6ToolsAction(
        "air6SchedulerOp",
        JSONObject().put("op", "toggle").put("id", id).put("enabled", enabled),
    )

    fun deleteAir6Task(id: String) = applyAir6ToolsAction(
        "air6SchedulerOp",
        JSONObject().put("op", "delete").put("id", id),
    )

    fun saveAir6Task(name: String, cron: String, action: String, paramValue: String, enabled: Boolean) = applyAir6ToolsAction(
        "air6SchedulerOp",
        JSONObject().put("op", "save").put("name", name).put("cron", cron).put("action", action).put("paramValue", paramValue).put("enabled", enabled),
    )

    fun setAir6SmsStorage(mode: String) = applyAir6ToolsAction("air6SetSmsStorage", JSONObject().put("mode", mode))

    fun saveAir6SmsForward(cfg: Air6CmodemState) = applyAir6ToolsAction(
        "air6SetSmsForward",
        JSONObject()
            .put("forward_enable", cfg.smsForwardEnable)
            .put("forward_number", cfg.smsForwardNumber)
            .put("serverchan_enable", cfg.smsServerchanEnable)
            .put("serverchan_sendkey", cfg.smsServerchanSendkey)
            .put("email_enable", cfg.smsEmailEnable)
            .put("email_smtp_server", cfg.smsEmailSmtpServer)
            .put("email_smtp_port", cfg.smsEmailSmtpPort)
            .put("email_smtp_security", cfg.smsEmailSmtpSecurity)
            .put("email_smtp_user", cfg.smsEmailSmtpUser)
            .put("email_smtp_password", cfg.smsEmailSmtpPassword)
            .put("email_from", cfg.smsEmailFrom)
            .put("email_to", cfg.smsEmailTo)
            .put("email_subject", cfg.smsEmailSubject)
            .put("delete_rule", cfg.smsDeleteRule)
            .put("cleanup_threshold", cfg.smsCleanupThreshold)
            .put("cleanup_keep", cfg.smsCleanupKeep),
    )

    fun saveAir6MultiCells(lines: List<String>) = applyAir6ToolsAction(
        "air6SetMultiCells",
        JSONObject().put("cells", JSONArray(lines)),
    )

    override fun onCleared() {
        super.onCleared()
        pingJob?.cancel()
        stopPolling()
        val h = sessionHandle
        sessionHandle = 0L
        if (h != 0L) LinkTowerNative.nativeDisconnect(h)
    }
}
