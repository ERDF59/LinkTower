package com.linktower.cpe

import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.core.content.ContextCompat
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.linktower.cpe.core.LinkTowerViewModel
import com.linktower.cpe.core.NavTab
import com.linktower.cpe.core.ThemeMode
import com.linktower.cpe.ui.components.LinkTowerDock
import com.linktower.cpe.ui.components.LinkTowerRail
import com.linktower.cpe.ui.components.LinkTowerTopBar
import com.linktower.cpe.ui.screens.ConnectScreen
import com.linktower.cpe.ui.screens.DashboardScreen
import com.linktower.cpe.ui.screens.DeviceScreen
import com.linktower.cpe.ui.screens.LoginScreen
import com.linktower.cpe.ui.screens.RadioScreen
import com.linktower.cpe.ui.screens.SmsScreen
import com.linktower.cpe.ui.theme.LinkTowerTheme
import com.linktower.cpe.ui.theme.LocalSoftPalette

private const val PERM_ACCESS_LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK"

class MainActivity : ComponentActivity() {
    private val vm: LinkTowerViewModel by viewModels()

    private fun hasLocalNetworkPermission(): Boolean {
        return Build.VERSION.SDK_INT < 36 ||
            ContextCompat.checkSelfPermission(this, PERM_ACCESS_LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val state by vm.state.collectAsState()
            val isDark = when (state.themeMode) {
                ThemeMode.SYSTEM -> isSystemInDarkTheme()
                ThemeMode.LIGHT -> false
                ThemeMode.DARK -> true
            }
            LaunchedEffect(isDark) {
                enableEdgeToEdge(
                    statusBarStyle = if (isDark) {
                        SystemBarStyle.dark(Color.TRANSPARENT)
                    } else {
                        SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
                    },
                    navigationBarStyle = if (isDark) {
                        SystemBarStyle.dark(Color.TRANSPARENT)
                    } else {
                        SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
                    },
                )
            }

            LinkTowerTheme(
                themeMode = state.themeMode,
                dynamicColor = state.dynamicColor,
            ) {
                val soft = LocalSoftPalette.current
                val snackbar = remember { SnackbarHostState() }
                var pendingAction by remember { mutableStateOf<(() -> Unit)?>(null) }
                val localNetLauncher = rememberLauncherForActivityResult(
                    contract = ActivityResultContracts.RequestPermission(),
                ) { granted ->
                    if (!granted) {
                        vm.showToast("需要“本地网络”权限才能连接局域网 CPE，请在权限设置中允许")
                    }
                    pendingAction?.invoke()
                    pendingAction = null
                }
                LaunchedEffect(Unit) {
                    if (!hasLocalNetworkPermission()) {
                        localNetLauncher.launch(PERM_ACCESS_LOCAL_NETWORK)
                    }
                }
                LaunchedEffect(state.toast) {
                    state.toast?.let { msg ->
                        snackbar.showSnackbar(msg)
                        vm.clearToast()
                    }
                }

                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(soft.canvas),
                ) {
                    if (state.showLogin || (!state.connected && state.activeProfile == null)) {
                        LoginScreen(
                            state = state,
                            onConnect = { name, host, user, pass, preferred ->
                                if (!hasLocalNetworkPermission()) {
                                    pendingAction = { vm.connectWithCredentials(name, host, user, pass, preferred) }
                                    localNetLauncher.launch(PERM_ACCESS_LOCAL_NETWORK)
                                } else {
                                    vm.connectWithCredentials(name, host, user, pass, preferred)
                                }
                            },
                            onSwitchProfile = { profile ->
                                if (!hasLocalNetworkPermission()) {
                                    pendingAction = { vm.switchProfile(profile) }
                                    localNetLauncher.launch(PERM_ACCESS_LOCAL_NETWORK)
                                } else {
                                    vm.switchProfile(profile)
                                }
                            },
                            onDeleteProfile = vm::deleteProfile,
                            onDismiss = if (state.connected) ({ vm.openLogin(false) }) else null,
                        )
                    } else {
                        BoxWithConstraints(
                            modifier = Modifier
                                .fillMaxSize()
                                .statusBarsPadding(),
                        ) {
                            val isWide = maxWidth >= 600.dp
                            Row(modifier = Modifier.fillMaxSize()) {
                                if (isWide) {
                                    LinkTowerRail(
                                        activeTab = state.activeTab,
                                        unreadSms = state.smsBox.unread,
                                        onSelect = vm::selectTab,
                                    )
                                }
                                Column(modifier = Modifier.weight(1f).fillMaxSize()) {
                                    LinkTowerTopBar(
                                        state = state,
                                        onOpenLogin = { vm.openLogin(true) },
                                        onRefresh = {
                                            vm.refreshNow(true)
                                            when (state.activeTab) {
                                                NavTab.RADIO -> {
                                                    vm.refreshRadioControls()
                                                    if (state.snapshot.family == "zlt") vm.refreshNetworkConfig()
                                                    if (state.snapshot.family == "air6") vm.refreshAir6Tools()
                                                }
                                                NavTab.CONNECT -> {
                                                    vm.refreshWifi()
                                                    vm.refreshClients()
                                                    if (state.snapshot.family == "zlt") {
                                                        vm.refreshEsim()
                                                        vm.refreshNetworkConfig()
                                                    }
                                                }
                                                NavTab.SMS -> {
                                                    vm.refreshSms()
                                                    if (state.snapshot.family == "air6") vm.refreshAir6Tools()
                                                }
                                                NavTab.DEVICE -> {
                                                    if (state.snapshot.family == "zlt") vm.refreshRestartSchedule()
                                                    if (state.snapshot.family == "air6") vm.refreshAir6Tools()
                                                }
                                                NavTab.DASHBOARD -> Unit
                                            }
                                        },
                                        onClickSignal = {
                                            if (state.activeTab != NavTab.RADIO) vm.selectTab(NavTab.RADIO)
                                        },
                                    )
                                    Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                                        Crossfade(
                                            targetState = state.activeTab,
                                            animationSpec = tween(180),
                                            label = "tabCrossfade",
                                        ) { tab ->
                                            when (tab) {
                                                NavTab.DASHBOARD -> DashboardScreen(
                                                    state = state,
                                                    isWide = isWide,
                                                    onSaveQuota = vm::saveQuota,
                                                    onJumpTab = vm::selectTab,
                                                )
                                                NavTab.RADIO -> RadioScreen(
                                                    state = state,
                                                    isWide = isWide,
                                                    onApplyRat = vm::applyRatMode,
                                                    onApplyBands = vm::applyBands,
                                                    onLockCell = vm::lockCell,
                                                    onUnlockCell = vm::unlockCell,
                                                    onScanCells = vm::scanCells,
                                                    onSaveAntenna = vm::saveAntennaMode,
                                                    onSetMobileNet = vm::setMobileNet,
                                                    onRedial = vm::redialNetwork,
                                                    onSaveApnBase = vm::saveApnBase,
                                                    onSetAir6Cfun = vm::setAir6Cfun,
                                                    onSetAir6Failover = vm::setAir6Failover,
                                                    onSetAir6RfPower = vm::setAir6RfPower,
                                                    onSaveAir6MultiCells = vm::saveAir6MultiCells,
                                                    onSetAir6CaSwitch = vm::setAir6CaSwitch,
                                                    onSetAir6CaCount = vm::setAir6CaCount,
                                                    onLoadAir6BandRoles = vm::loadAir6BandRoles,
                                                    onApplyAir6BandRoles = vm::applyAir6BandRoles,
                                                )
                                                NavTab.CONNECT -> ConnectScreen(
                                                    state = state,
                                                    isWide = isWide,
                                                    onSaveWifi = vm::saveWifi,
                                                    onSwitchSim = vm::switchSimSlot,
                                                    onSwitchEsimProfile = vm::switchEsimProfile,
                                                    onSaveEsimUrl = vm::saveEsimUrl,
                                                    onDownloadEsim = vm::downloadEsim,
                                                    onResetEsim = vm::resetEsim,
                                                    onSaveDhcp = vm::saveDhcp,
                                                    onSaveIpPassthrough = vm::saveIpPassthrough,
                                                    onSaveUpnp = vm::saveUpnp,
                                                    onSaveDmz = vm::saveDmz,
                                                    onSaveRemoteWeb = vm::saveRemoteWeb,
                                                    onToast = vm::showToast,
                                                )
                                                NavTab.SMS -> SmsScreen(
                                                    state = state,
                                                    isWide = isWide,
                                                    onSend = vm::sendSms,
                                                    onDelete = vm::deleteSms,
                                                    onMarkRead = vm::markSmsRead,
                                                    onSetAir6SmsStorage = vm::setAir6SmsStorage,
                                                    onSaveAir6SmsForward = vm::saveAir6SmsForward,
                                                    onToast = vm::showToast,
                                                )
                                                NavTab.DEVICE -> DeviceScreen(
                                                    state = state,
                                                    isWide = isWide,
                                                    onSetTheme = vm::setThemeMode,
                                                    onSetDynamicColor = vm::setDynamicColor,
                                                    onSetRefreshSec = vm::setRefreshSeconds,
                                                    onSendAt = vm::sendAt,
                                                    onClearAt = vm::clearAtOutput,
                                                    onStartPing = vm::startPing,
                                                    onStopPing = vm::stopPing,
                                                    onClearPing = vm::clearPing,
                                                    onSaveRestart = vm::saveRestartSchedule,
                                                    onCheckFota = vm::checkFota,
                                                    onReboot = vm::rebootDevice,
                                                    onSetAir6Usb = vm::setAir6Usb,
                                                    onSetAir6Imei = vm::setAir6Imei,
                                                    onToggleAir6Task = vm::toggleAir6Task,
                                                    onDeleteAir6Task = vm::deleteAir6Task,
                                                    onSaveAir6Task = vm::saveAir6Task,
                                                    onOpenLogin = { vm.openLogin(true) },
                                                    onDisconnect = vm::disconnect,
                                                    onToast = vm::showToast,
                                                )
                                            }
                                        }
                                        if (!isWide) {
                                            LinkTowerDock(
                                                activeTab = state.activeTab,
                                                unreadSms = state.smsBox.unread,
                                                onSelect = vm::selectTab,
                                                modifier = Modifier.align(Alignment.BottomCenter),
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }

                    SnackbarHost(
                        hostState = snackbar,
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .navigationBarsPadding()
                            .padding(bottom = 86.dp),
                    )
                }
            }
        }
    }

    override fun onStart() {
        super.onStart()
        vm.setForeground(true)
    }

    override fun onStop() {
        super.onStop()
        vm.setForeground(false)
    }
}
