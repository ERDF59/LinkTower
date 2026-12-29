package com.linktower.cpe.core

import org.json.JSONArray
import org.json.JSONObject

object LinkTowerNative {
    init {
        System.loadLibrary("linktower_core")
    }

    external fun nativeVersion(): String
    external fun nativeConnect(
        transport: OkHttpTransport,
        host: String,
        user: String,
        pass: String,
        preferredMode: String,
    ): String

    external fun nativeSample(
        handle: Long,
        transport: OkHttpTransport,
        forceFull: Boolean,
    ): String

    external fun nativeSpeed(
        handle: Long,
        transport: OkHttpTransport,
    ): String

    external fun nativeExecute(
        handle: Long,
        transport: OkHttpTransport,
        action: String,
        payloadJson: String,
    ): String

    external fun nativeDisconnect(handle: Long)

    fun parseConnect(raw: String): ConnectResult {
        val o = JSONObject(raw)
        return ConnectResult(
            ok = o.optBoolean("ok"),
            handle = o.optLong("handle"),
            family = o.optString("family"),
            label = o.optString("label"),
            errorCode = o.optString("errorCode").takeIf { it.isNotBlank() && it != "null" },
            message = o.optString("message"),
            snapshot = o.optJSONObject("snapshot")?.let(::parseSnapshot),
        )
    }

    fun parseSnapshot(o: JSONObject): DeviceSnapshot {
        val id = o.optJSONObject("identity") ?: JSONObject()
        val rf = o.optJSONObject("rf") ?: JSONObject()
        val tr = o.optJSONObject("traffic") ?: JSONObject()
        val sys = o.optJSONObject("system") ?: JSONObject()
        val carriers = o.optJSONArray("carriers")?.let { arr ->
            List(arr.length()) { i ->
                val c = arr.getJSONObject(i)
                CarrierInfo(
                    role = c.optString("role"),
                    rat = c.optString("rat"),
                    band = c.optString("band"),
                    dlMhz = c.optDoubleOrNull("dlMhz"),
                    arfcn = c.optString("arfcn"),
                    pci = c.optString("pci"),
                    rsrp = c.optDoubleOrNull("rsrp"),
                    rsrq = c.optDoubleOrNull("rsrq"),
                    sinr = c.optDoubleOrNull("sinr"),
                )
            }
        }.orEmpty()
        val neighbors = parseCellList(o.optJSONArray("neighbors"))
        val ssids = o.optJSONArray("ssids")?.let { arr ->
            List(arr.length()) { arr.optString(it) }.filter { it.isNotBlank() }
        }.orEmpty()

        return DeviceSnapshot(
            family = o.optString("family"),
            online = o.optBoolean("online"),
            identity = DeviceIdentity(
                vendor = id.optString("vendor"),
                model = id.optString("model", "CPE"),
                fwVersion = id.optString("fwVersion", "--"),
                hwVersion = id.optString("hwVersion", "--"),
                buildDate = id.optString("buildDate"),
                imei = id.optString("imei"),
                imsi = id.optString("imsi"),
                iccid = id.optString("iccid"),
                sn = id.optString("sn"),
                mac = id.optString("mac"),
                phone = id.optString("phone"),
                operator = id.optString("operator", "--"),
                plmn = id.optString("plmn"),
                apn = id.optString("apn"),
                simSlot = id.optString("simSlot"),
                simStatus = id.optString("simStatus"),
                wanIp = id.optString("wanIp"),
                wanIpv6 = id.optString("wanIpv6"),
                lanIp = id.optString("lanIp"),
            ),
            rf = RfTelemetry(
                rsrp = rf.optDoubleOrNull("rsrp"),
                rsrq = rf.optDoubleOrNull("rsrq"),
                sinr = rf.optDoubleOrNull("sinr"),
                rssi = rf.optDoubleOrNull("rssi"),
                score = rf.optDoubleOrNull("score"),
                gradeText = rf.optString("gradeText", "等待数据"),
                gradeTone = rf.optString("gradeTone", "indigo"),
                rank = rf.optString("rank"),
                cqi = rf.optString("cqi"),
                dlMcs = rf.optString("dlMcs"),
                ulMcs = rf.optString("ulMcs"),
                maxDlQam = rf.optString("maxDlQam"),
                maxUlQam = rf.optString("maxUlQam"),
                bler = rf.optString("bler"),
                gnbId = rf.optString("gnbId"),
                cellId = rf.optString("cellId"),
                tac = rf.optString("tac"),
                cgi = rf.optString("cgi"),
                caSummary = rf.optString("caSummary", "--"),
                bandTag = rf.optString("bandTag", "--"),
                ratMode = rf.optString("ratMode", "--"),
                rawMode = rf.optString("rawMode", "--"),
                txPowerPusch = rf.optString("txPowerPusch"),
                txPowerPucch = rf.optString("txPowerPucch"),
            ),
            traffic = TrafficInfo(
                monthTotalGb = tr.optDoubleOrNull("monthTotalGb"),
                monthDlGb = tr.optDoubleOrNull("monthDlGb"),
                monthUlGb = tr.optDoubleOrNull("monthUlGb"),
                todayGb = tr.optDoubleOrNull("todayGb"),
                downKbps = tr.optDouble("downKbps", 0.0),
                upKbps = tr.optDouble("upKbps", 0.0),
            ),
            system = SystemInfo(
                cpuPct = sys.optDoubleOrNull("cpuPct"),
                ramPct = sys.optDoubleOrNull("ramPct"),
                ramUsedKb = sys.optLong("ramUsedKb"),
                ramTotalKb = sys.optLong("ramTotalKb"),
                flashPct = if (sys.has("flashPct") && !sys.isNull("flashPct")) sys.optInt("flashPct") else null,
                tempC = sys.optDoubleOrNull("tempC"),
                uptimeSec = sys.optLong("uptimeSec"),
                uptimeText = sys.optString("uptimeText", "--"),
                onlineDuration = sys.optString("onlineDuration"),
            ),
            carriers = carriers,
            neighbors = neighbors,
            clientCount = o.optInt("clientCount"),
            ssids = ssids,
            smsUnread = o.optInt("smsUnread"),
            updatedAtMs = o.optLong("updatedAtMs"),
        )
    }

    fun parseCellList(arr: JSONArray?): List<CellInfo> {
        if (arr == null) return emptyList()
        return List(arr.length()) { i ->
            val n = arr.getJSONObject(i)
            CellInfo(
                rat = n.optString("rat"),
                band = n.optString("band"),
                bandNote = n.optString("bandNote"),
                pci = n.optString("pci"),
                arfcn = n.optString("arfcn"),
                rsrp = n.optDoubleOrNull("rsrp"),
                rsrq = n.optDoubleOrNull("rsrq"),
                sinr = n.optDoubleOrNull("sinr"),
                barPct = n.optInt("barPct", 4),
                tone = n.optString("tone", "indigo"),
            )
        }
    }

    fun parseSpeed(o: JSONObject): SpeedSnapshot = SpeedSnapshot(
        downKbps = o.optDouble("downKbps", 0.0),
        upKbps = o.optDouble("upKbps", 0.0),
        downMbps = o.optDouble("downMbps", 0.0),
        upMbps = o.optDouble("upMbps", 0.0),
    )

    fun parseWifiList(arr: JSONArray?): List<WifiBandInfo> {
        if (arr == null) return emptyList()
        return List(arr.length()) { i ->
            val w = arr.getJSONObject(i)
            WifiBandInfo(
                band = w.optString("band"),
                key = w.optString("key"),
                enabled = w.optBoolean("enabled"),
                hidden = w.optBoolean("hidden"),
                ssid = w.optString("ssid"),
                authType = w.optString("authType"),
                channel = w.optString("channel"),
            )
        }
    }

    fun parseClients(arr: JSONArray?): List<ClientDevice> {
        if (arr == null) return emptyList()
        return List(arr.length()) { i ->
            val c = arr.getJSONObject(i)
            ClientDevice(
                name = c.optString("name", "未命名设备"),
                mac = c.optString("mac"),
                ipv4 = c.optString("ipv4"),
                ipv6 = c.optString("ipv6"),
                link = c.optString("link"),
                bandKey = c.optString("bandKey"),
                ssid = c.optString("ssid"),
                rssi = c.optString("rssi"),
                txRate = c.optString("txRate"),
                rxRate = c.optString("rxRate"),
            )
        }
    }

    fun parseSmsBox(o: JSONObject): SmsBoxData {
        fun list(key: String): List<SmsMessage> {
            val arr = o.optJSONArray(key) ?: return emptyList()
            return List(arr.length()) { i ->
                val m = arr.getJSONObject(i)
                SmsMessage(
                    id = m.optString("id"),
                    rawId = m.optString("rawId"),
                    outgoing = m.optBoolean("outgoing"),
                    peer = m.optString("peer"),
                    time = m.optString("time"),
                    body = m.optString("body"),
                    unread = m.optBoolean("unread"),
                    otpCode = m.optString("otpCode").takeIf { it.isNotBlank() && it != "null" },
                    readKey = m.optString("readKey"),
                )
            }
        }
        return SmsBoxData(inbox = list("inbox"), sent = list("sent"), unread = o.optInt("unread"))
    }

    fun parseEsim(o: JSONObject): EsimState {
        val profiles = o.optJSONArray("profiles")?.let { arr ->
            List(arr.length()) { i ->
                val p = arr.getJSONObject(i)
                EsimProfile(
                    profileType = p.optString("profileType"),
                    iccid = p.optString("iccid"),
                    apn = p.optString("apn"),
                    active = p.optBoolean("active"),
                )
            }
        }.orEmpty()
        return EsimState(
            cardType = o.optString("cardType", "0"),
            cardMode = o.optString("cardMode", "0"),
            autoSwitch = o.optBoolean("autoSwitch"),
            status = o.optString("status", "0"),
            vendor = o.optString("vendor"),
            eid = o.optString("eid"),
            iccid = o.optString("iccid"),
            esimUrl = o.optString("esimUrl"),
            profiles = profiles,
        )
    }

    fun parseRadioControls(o: JSONObject): RadioControlState {
        val bands = o.optJSONObject("bands") ?: JSONObject()
        val lock = o.optJSONObject("cellLock") ?: JSONObject()
        fun intList(obj: JSONObject, key: String): List<Int> {
            val a = obj.optJSONArray(key) ?: return emptyList()
            return List(a.length()) { a.optInt(it) }
        }
        val opts = o.optJSONArray("ratOptions")?.let { arr ->
            List(arr.length()) { i ->
                val r = arr.getJSONObject(i)
                RatOption(r.optString("value"), r.optString("label"))
            }
        }.orEmpty()
        return RadioControlState(
            ratMode = o.optString("ratMode"),
            ratOptions = opts,
            bands = BandState(
                nrSupported = intList(bands, "nrSupported").ifEmpty { listOf(1, 3, 5, 8, 28, 41, 77, 78, 79) },
                nrSelected = intList(bands, "nrSelected"),
                lteSupported = intList(bands, "lteSupported").ifEmpty { listOf(1, 3, 5, 8, 38, 39, 40, 41) },
                lteSelected = intList(bands, "lteSelected"),
                isLocked = bands.optBoolean("isLocked"),
            ),
            cellLock = CellLockState(
                rat = lock.optString("rat", "nr"),
                locked = lock.optBoolean("locked"),
                pci = lock.optString("pci"),
                arfcn = lock.optString("arfcn"),
                band = lock.optString("band"),
            ),
            antennaMode = o.optString("antennaMode", "0"),
        )
    }

    fun parseRestart(o: JSONObject): RestartSchedule {
        val days = o.optJSONArray("weekDays")?.let { a -> List(a.length()) { a.optString(it) } }.orEmpty()
        return RestartSchedule(
            enabled = o.optBoolean("enabled"),
            mode = o.optString("mode", "0"),
            hour = o.optString("hour", "04"),
            minute = o.optString("minute", "00"),
            idleStart = o.optString("idleStart", "02:00"),
            idleEnd = o.optString("idleEnd", "05:00"),
            periodicHours = o.optString("periodicHours", "72"),
            weekDays = days,
        )
    }

    fun parseFota(o: JSONObject): FotaState = FotaState(
        currentVersion = o.optString("currentVersion", "--"),
        latestVersion = o.optString("latestVersion", "--"),
        hasUpdate = o.optBoolean("hasUpdate"),
        autoCheck = o.optBoolean("autoCheck"),
        message = o.optString("message"),
    )

    fun parseNetworkConfig(o: JSONObject): NetworkConfigState = NetworkConfigState(
        dialMode = o.optBoolean("dialMode", true),
        flightMode = o.optBoolean("flightMode", false),
        roamingEnable = o.optBoolean("roamingEnable", true),
        nrCa = o.optBoolean("nrCa", true),
        lteCa = o.optBoolean("lteCa", true),
        pdpType = o.optString("pdpType", "IPV4V6").ifBlank { "IPV4V6" },
        apnNat = o.optBoolean("apnNat", true),
        apnMtu = o.optString("apnMtu", "1500").ifBlank { "1500" },
        lanIp = o.optString("lanIp", "192.168.0.1"),
        netMask = o.optString("netMask", "255.255.255.0"),
        dhcpServer = o.optBoolean("dhcpServer", true),
        mainDns = o.optString("mainDns"),
        viceDns = o.optString("viceDns"),
        ipBegin = o.optString("ipBegin"),
        ipEnd = o.optString("ipEnd"),
        expireTime = o.optString("expireTime", "24h"),
        ipv6Mode = o.optString("ipv6Mode", "0").ifBlank { "0" },
        ipPassthrough = o.optBoolean("ipPassthrough", false),
        ipPassMode = o.optString("ipPassMode", "0").ifBlank { "0" },
        ipPassMac = o.optString("ipPassMac"),
        upnpEnabled = o.optBoolean("upnpEnabled", false),
        dmzEnabled = o.optBoolean("dmzEnabled", false),
        dmzIp = o.optString("dmzIp"),
        remoteHttpPort = o.optString("remoteHttpPort", "80").ifBlank { "80" },
        remoteHttpsPort = o.optString("remoteHttpsPort", "443").ifBlank { "443" },
    )

    fun parseAir6Tools(o: JSONObject): Air6CmodemState {
        val tasksArr = o.optJSONArray("tasks")
        val tasks = if (tasksArr != null) {
            List(tasksArr.length()) { i ->
                val t = tasksArr.getJSONObject(i)
                Air6Task(
                    id = t.optString("id"),
                    name = t.optString("name"),
                    enabled = t.optBoolean("enabled"),
                    cron = t.optString("cron"),
                    action = t.optString("action"),
                    summary = t.optString("summary"),
                )
            }
        } else emptyList()
        val cellsArr = o.optJSONArray("multiLockCells")
        val cells = if (cellsArr != null) List(cellsArr.length()) { cellsArr.optString(it) } else emptyList()
        return Air6CmodemState(
            cfunMode = o.optString("cfunMode"),
            cfunLabel = o.optString("cfunLabel"),
            usbSupported = o.optBoolean("usbSupported"),
            usbCurrent = o.optString("usbCurrent"),
            usbMode = o.optString("usbMode"),
            usbRebootRequired = o.optBoolean("usbRebootRequired"),
            imei = o.optString("imei"),
            failoverBandEnabled = o.optBoolean("failoverBandEnabled"),
            failoverBandTimeout = o.optInt("failoverBandTimeout", 90),
            failoverPciEnabled = o.optBoolean("failoverPciEnabled"),
            failoverPciTimeout = o.optInt("failoverPciTimeout", 90),
            schedulerRunning = o.optBoolean("schedulerRunning"),
            tasks = tasks,
            smsStorageMode = o.optString("smsStorageMode", "ME").ifBlank { "ME" },
            smsStorageUsed = o.optInt("smsStorageUsed"),
            smsStorageTotal = o.optInt("smsStorageTotal"),
            smsForwardEnable = o.optBoolean("smsForwardEnable"),
            smsForwardNumber = o.optString("smsForwardNumber"),
            smsServerchanEnable = o.optBoolean("smsServerchanEnable"),
            smsServerchanSendkey = o.optString("smsServerchanSendkey"),
            smsEmailEnable = o.optBoolean("smsEmailEnable"),
            smsEmailSmtpServer = o.optString("smsEmailSmtpServer"),
            smsEmailSmtpPort = o.optInt("smsEmailSmtpPort", 587),
            smsEmailSmtpSecurity = o.optString("smsEmailSmtpSecurity", "starttls").ifBlank { "starttls" },
            smsEmailSmtpUser = o.optString("smsEmailSmtpUser"),
            smsEmailSmtpPassword = o.optString("smsEmailSmtpPassword"),
            smsEmailFrom = o.optString("smsEmailFrom"),
            smsEmailTo = o.optString("smsEmailTo"),
            smsEmailSubject = o.optString("smsEmailSubject", "CModem SMS").ifBlank { "CModem SMS" },
            smsDeleteRule = o.optString("smsDeleteRule", "none").ifBlank { "none" },
            smsCleanupThreshold = o.optInt("smsCleanupThreshold", 90),
            smsCleanupKeep = o.optInt("smsCleanupKeep", 20),
            multiLockCells = cells,
            caSupported = o.optBoolean("caSupported"),
            caLteEnabled = if (o.has("caLteEnabled") && !o.isNull("caLteEnabled")) o.optBoolean("caLteEnabled") else null,
            caNrEnabled = if (o.has("caNrEnabled") && !o.isNull("caNrEnabled")) o.optBoolean("caNrEnabled") else null,
            caDlCount = if (o.has("caDlCount") && !o.isNull("caDlCount")) o.optInt("caDlCount") else null,
            caUlCount = if (o.has("caUlCount") && !o.isNull("caUlCount")) o.optInt("caUlCount") else null,
        )
    }

    fun parseAir6BandRoles(o: JSONObject): Pair<Boolean, List<Air6BandRole>> {
        val supported = o.optBoolean("supported")
        val arr = o.optJSONArray("bands")
        val list = if (arr != null) {
            List(arr.length()) { i ->
                val item = arr.getJSONObject(i)
                Air6BandRole(
                    rat = item.optInt("rat", 128),
                    band = item.optInt("band", 0),
                    mask = item.optInt("mask", 3),
                    configured = item.optBoolean("configured"),
                )
            }
        } else emptyList()
        return supported to list
    }

    private fun JSONObject.optDoubleOrNull(key: String): Double? =
        if (has(key) && !isNull(key)) optDouble(key).takeIf { it.isFinite() } else null
}
