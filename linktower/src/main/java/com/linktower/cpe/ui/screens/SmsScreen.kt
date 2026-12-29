package com.linktower.cpe.ui.screens

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Reply
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.DoneAll
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.linktower.cpe.core.Air6CmodemState
import com.linktower.cpe.core.SmsMessage
import com.linktower.cpe.core.UiState
import com.linktower.cpe.ui.components.BentoCard
import com.linktower.cpe.ui.theme.LocalSoftPalette

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SmsScreen(
    state: UiState,
    isWide: Boolean,
    onSend: (to: String, body: String) -> Unit,
    onDelete: (rawId: String, outgoing: Boolean) -> Unit,
    onMarkRead: (List<SmsMessage>) -> Unit,
    onSetAir6SmsStorage: (String) -> Unit,
    onSaveAir6SmsForward: (Air6CmodemState) -> Unit,
    onToast: (String) -> Unit,
) {
    val soft = LocalSoftPalette.current
    val context = LocalContext.current
    var showSent by remember { mutableStateOf(false) }
    var query by remember { mutableStateOf("") }
    var showCompose by remember { mutableStateOf(false) }
    var showAir6SmsCfg by remember { mutableStateOf(false) }
    var composeTo by remember { mutableStateOf("") }
    var composeBody by remember { mutableStateOf("") }
    var deleteTarget by remember { mutableStateOf<SmsMessage?>(null) }
    var expandedIds by remember { mutableStateOf(setOf<String>()) }

    val sourceList = if (showSent) state.smsBox.sent else state.smsBox.inbox
    val filtered = remember(sourceList, query) {
        val q = query.trim().lowercase()
        if (q.isEmpty()) sourceList
        else sourceList.filter { it.peer.lowercase().contains(q) || it.body.lowercase().contains(q) }
    }

    Box(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 12.dp)
                .padding(top = 4.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("短信中心", color = soft.textPrimary, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold)
                if (state.smsBox.unread > 0) {
                    Box(
                        modifier = Modifier
                            .clip(CircleShape)
                            .background(Color(0xFFEF4444))
                            .padding(horizontal = 8.dp, vertical = 2.dp),
                    ) {
                        Text("${state.smsBox.unread} 未读", color = Color.White, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                    }
                    Surface(
                        shape = CircleShape,
                        color = soft.accentSoft,
                        onClick = { onMarkRead(state.smsBox.inbox.filter { it.unread }) },
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(Icons.Rounded.DoneAll, contentDescription = null, tint = soft.accent, modifier = Modifier.size(13.dp))
                            Spacer(Modifier.width(3.dp))
                            Text("全部已读", color = soft.accent, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }
            }

            Spacer(Modifier.height(6.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                FilterChip(
                    selected = !showSent,
                    onClick = { showSent = false },
                    label = { Text("收件箱 (${state.smsBox.inbox.size})") },
                )
                FilterChip(
                    selected = showSent,
                    onClick = { showSent = true },
                    label = { Text("已发送 (${state.smsBox.sent.size})") },
                )
                if (state.snapshot.family == "air6") {
                    Spacer(Modifier.weight(1f))
                    Surface(
                        shape = CircleShape,
                        color = soft.card,
                        onClick = { showAir6SmsCfg = true },
                    ) {
                        Row(
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(Icons.Rounded.Settings, contentDescription = null, tint = soft.accent, modifier = Modifier.size(14.dp))
                            Spacer(Modifier.width(4.dp))
                            Text("转发与存储", color = soft.accent, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }
            }
            Spacer(Modifier.height(6.dp))
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                placeholder = { Text("搜索号码或短信内容") },
                leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null) },
                singleLine = true,
                shape = RoundedCornerShape(16.dp),
                modifier = Modifier.fillMaxWidth(),
            )
            Spacer(Modifier.height(8.dp))

            if (filtered.isEmpty()) {
                Box(modifier = Modifier.fillMaxWidth().weight(1f), contentAlignment = Alignment.Center) {
                    Text("暂无短信", color = soft.textMuted, fontSize = 14.sp)
                }
            } else {
                val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
                LazyColumn(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    contentPadding = PaddingValues(bottom = (if (isWide) 84.dp else 156.dp) + navBottom),
                ) {
                    items(filtered, key = { it.id }) { msg ->
                        val expanded = msg.id in expandedIds
                        var hasOverflow by remember(msg.id, msg.body) { mutableStateOf(false) }
                        val canToggle = hasOverflow || expanded

                        BentoCard(
                            modifier = Modifier
                                .fillMaxWidth()
                                .animateContentSize(),
                            padding = 12.dp,
                            onClick = if (canToggle || msg.unread) {
                                {
                                    if (msg.unread) onMarkRead(listOf(msg))
                                    if (canToggle) {
                                        expandedIds = if (expanded) expandedIds - msg.id else expandedIds + msg.id
                                    }
                                }
                            } else null,
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Row(
                                    modifier = Modifier.weight(1f),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    if (msg.unread) {
                                        Box(
                                            modifier = Modifier
                                                .size(7.dp)
                                                .clip(CircleShape)
                                                .background(soft.accent),
                                        )
                                        Spacer(Modifier.width(6.dp))
                                    }
                                    Text(
                                        msg.peer,
                                        color = soft.textPrimary,
                                        fontWeight = FontWeight.Bold,
                                        fontSize = 13.5.sp,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                Spacer(Modifier.width(8.dp))
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Text(msg.time, color = soft.textMuted, fontSize = 10.5.sp, maxLines = 1)
                                    if (state.snapshot.family != "fiberhome") {
                                        IconButton(onClick = { deleteTarget = msg }, modifier = Modifier.size(26.dp)) {
                                            Icon(Icons.Rounded.DeleteOutline, contentDescription = "删除", tint = soft.textMuted, modifier = Modifier.size(15.dp))
                                        }
                                    }
                                }
                            }
                            Spacer(Modifier.height(4.dp))
                            Text(
                                text = msg.body,
                                color = soft.textSecondary,
                                fontSize = 13.sp,
                                lineHeight = 18.5.sp,
                                maxLines = if (expanded) Int.MAX_VALUE else 3,
                                overflow = TextOverflow.Ellipsis,
                                onTextLayout = { layout ->
                                    if (!expanded) {
                                        hasOverflow = layout.hasVisualOverflow
                                    }
                                },
                            )
                            Spacer(Modifier.height(6.dp))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                val code = msg.otpCode
                                if (code != null) {
                                    Surface(
                                        shape = CircleShape,
                                        color = soft.accentSoft,
                                        onClick = {
                                            val cm = context.getSystemService(ClipboardManager::class.java)
                                            cm?.setPrimaryClip(ClipData.newPlainText("OTP", code))
                                            onToast("已复制验证码 $code")
                                        },
                                    ) {
                                        Row(
                                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                        ) {
                                            Icon(Icons.Rounded.ContentCopy, contentDescription = null, tint = soft.accent, modifier = Modifier.size(13.dp))
                                            Spacer(Modifier.width(5.dp))
                                            Text("复制验证码 $code", color = soft.accent, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                                        }
                                    }
                                } else {
                                    Spacer(Modifier.width(1.dp))
                                }
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                                ) {
                                    if (canToggle) {
                                        Text(
                                            text = if (expanded) "收起 ▴" else "展开全文 ▾",
                                            color = soft.accent,
                                            fontSize = 11.5.sp,
                                            fontWeight = FontWeight.SemiBold,
                                            modifier = Modifier
                                                .clip(RoundedCornerShape(6.dp))
                                                .clickable {
                                                    expandedIds = if (expanded) expandedIds - msg.id else expandedIds + msg.id
                                                }
                                                .padding(horizontal = 4.dp, vertical = 2.dp),
                                        )
                                    }
                                    IconButton(
                                        onClick = {
                                            val cm = context.getSystemService(ClipboardManager::class.java)
                                            cm?.setPrimaryClip(ClipData.newPlainText("SMS", msg.body))
                                            onToast("已复制短信全文")
                                        },
                                        modifier = Modifier.size(28.dp),
                                    ) {
                                        Icon(Icons.Rounded.ContentCopy, contentDescription = "复制全文", tint = soft.textMuted, modifier = Modifier.size(15.dp))
                                    }
                                    IconButton(
                                        onClick = {
                                            composeTo = msg.peer
                                            composeBody = ""
                                            showCompose = true
                                        },
                                        modifier = Modifier.size(28.dp),
                                    ) {
                                        Icon(Icons.AutoMirrored.Rounded.Reply, contentDescription = "回复", tint = soft.textMuted, modifier = Modifier.size(16.dp))
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        FloatingActionButton(
            onClick = {
                composeTo = ""
                composeBody = ""
                showCompose = true
            },
            containerColor = soft.accent,
            contentColor = Color.White,
            modifier = Modifier
                .align(Alignment.BottomEnd)
                .navigationBarsPadding()
                .padding(end = 16.dp, bottom = if (isWide) 18.dp else 84.dp),
        ) {
            Icon(Icons.Rounded.Add, contentDescription = "发送短信")
        }
    }

    if (showCompose) {
        AlertDialog(
            onDismissRequest = { showCompose = false },
            title = { Text("发送短信") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(value = composeTo, onValueChange = { composeTo = it }, label = { Text("接收号码") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    OutlinedTextField(value = composeBody, onValueChange = { composeBody = it }, label = { Text("短信内容") }, minLines = 3, modifier = Modifier.fillMaxWidth())
                    Text(
                        text = "${composeBody.length} 字",
                        color = soft.textMuted,
                        fontSize = 11.sp,
                        modifier = Modifier.align(Alignment.End),
                    )
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        showCompose = false
                        onSend(composeTo, composeBody)
                    },
                    enabled = composeTo.isNotBlank() && composeBody.isNotBlank(),
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                ) { Text("发送") }
            },
            dismissButton = { TextButton(onClick = { showCompose = false }) { Text("取消") } },
        )
    }

    deleteTarget?.let { target ->
        AlertDialog(
            onDismissRequest = { deleteTarget = null },
            title = { Text("删除短信") },
            text = { Text("确认删除来自 ${target.peer} 的这条短信？") },
            confirmButton = {
                Button(
                    colors = ButtonDefaults.buttonColors(containerColor = soft.badFg),
                    onClick = {
                        deleteTarget = null
                        onDelete(target.rawId, target.outgoing)
                    },
                ) { Text("删除") }
            },
            dismissButton = { TextButton(onClick = { deleteTarget = null }) { Text("取消") } },
        )
    }

    if (showAir6SmsCfg) {
        val a6 = state.air6Tools
        var storage by remember(a6.smsStorageMode) { mutableStateOf(a6.smsStorageMode.ifBlank { "ME" }) }
        var fwdEn by remember(a6.smsForwardEnable) { mutableStateOf(a6.smsForwardEnable) }
        var fwdNum by remember(a6.smsForwardNumber) { mutableStateOf(a6.smsForwardNumber) }
        var scEn by remember(a6.smsServerchanEnable) { mutableStateOf(a6.smsServerchanEnable) }
        var scKey by remember(a6.smsServerchanSendkey) { mutableStateOf(a6.smsServerchanSendkey) }
        var mailEn by remember(a6.smsEmailEnable) { mutableStateOf(a6.smsEmailEnable) }
        var mailHost by remember(a6.smsEmailSmtpServer) { mutableStateOf(a6.smsEmailSmtpServer) }
        var mailPort by remember(a6.smsEmailSmtpPort) { mutableStateOf(a6.smsEmailSmtpPort.toString()) }
        var mailUser by remember(a6.smsEmailSmtpUser) { mutableStateOf(a6.smsEmailSmtpUser) }
        var mailPass by remember(a6.smsEmailSmtpPassword) { mutableStateOf(a6.smsEmailSmtpPassword) }
        var mailFrom by remember(a6.smsEmailFrom) { mutableStateOf(a6.smsEmailFrom) }
        var mailTo by remember(a6.smsEmailTo) { mutableStateOf(a6.smsEmailTo) }
        var delRule by remember(a6.smsDeleteRule) { mutableStateOf(a6.smsDeleteRule.ifBlank { "none" }) }
        var keepTxt by remember(a6.smsCleanupKeep) { mutableStateOf(a6.smsCleanupKeep.toString()) }
        ModalBottomSheet(
            onDismissRequest = { showAir6SmsCfg = false },
            sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
            containerColor = soft.card,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .navigationBarsPadding()
                    .imePadding()
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 24.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("短信转发与存储", color = soft.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text("存储位置（已用 ${a6.smsStorageUsed} / ${a6.smsStorageTotal}）", color = soft.textSecondary, fontSize = 12.sp)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf("SIM", "ME", "MT").forEach { m ->
                        FilterChip(selected = storage == m, onClick = { storage = m }, label = { Text(m) })
                    }
                }
                OutlinedButton(
                    onClick = {
                        showAir6SmsCfg = false
                        onSetAir6SmsStorage(storage)
                    },
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("应用存储位置") }
                Box(Modifier.fillMaxWidth().height(1.dp).background(soft.hairline))
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("转发到号码", color = soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                    Switch(checked = fwdEn, onCheckedChange = { fwdEn = it })
                }
                if (fwdEn) OutlinedTextField(value = fwdNum, onValueChange = { fwdNum = it }, label = { Text("转发号码") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("Server 酱推送", color = soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                    Switch(checked = scEn, onCheckedChange = { scEn = it })
                }
                if (scEn) OutlinedTextField(value = scKey, onValueChange = { scKey = it }, label = { Text("SendKey") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("邮箱 SMTP 推送", color = soft.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                    Switch(checked = mailEn, onCheckedChange = { mailEn = it })
                }
                if (mailEn) {
                    OutlinedTextField(value = mailHost, onValueChange = { mailHost = it }, label = { Text("SMTP 服务器") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    OutlinedTextField(value = mailPort, onValueChange = { mailPort = it.filter(Char::isDigit) }, label = { Text("SMTP 端口") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    OutlinedTextField(value = mailUser, onValueChange = { mailUser = it }, label = { Text("账号") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    OutlinedTextField(value = mailPass, onValueChange = { mailPass = it }, label = { Text("密码") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    OutlinedTextField(value = mailFrom, onValueChange = { mailFrom = it }, label = { Text("发件地址") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                    OutlinedTextField(value = mailTo, onValueChange = { mailTo = it }, label = { Text("收件地址") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                }
                Text("自动清理规则", color = soft.textSecondary, fontSize = 12.sp)
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    listOf("none" to "关闭", "archive_local_oldest" to "转存清理", "low_space_forwarded_oldest" to "低空间").forEach { (k, l) ->
                        FilterChip(selected = delRule == k, onClick = { delRule = k }, label = { Text(l, fontSize = 11.5.sp) })
                    }
                }
                if (delRule != "none") {
                    OutlinedTextField(value = keepTxt, onValueChange = { keepTxt = it.filter(Char::isDigit) }, label = { Text("保留条数") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                }
                Button(
                    onClick = {
                        showAir6SmsCfg = false
                        onSaveAir6SmsForward(
                            a6.copy(
                                smsForwardEnable = fwdEn,
                                smsForwardNumber = fwdNum,
                                smsServerchanEnable = scEn,
                                smsServerchanSendkey = scKey,
                                smsEmailEnable = mailEn,
                                smsEmailSmtpServer = mailHost,
                                smsEmailSmtpPort = mailPort.toIntOrNull() ?: 587,
                                smsEmailSmtpUser = mailUser,
                                smsEmailSmtpPassword = mailPass,
                                smsEmailFrom = mailFrom,
                                smsEmailTo = mailTo,
                                smsDeleteRule = delRule,
                                smsCleanupKeep = keepTxt.toIntOrNull() ?: 20,
                            ),
                        )
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = soft.accent),
                    modifier = Modifier.fillMaxWidth(),
                ) { Text("保存转发与清理设置") }
            }
        }
    }
}
