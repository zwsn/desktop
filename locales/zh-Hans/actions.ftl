# A row's right-click menu in the message list.

actions-menu-mark-read = 标记为已读
actions-menu-mark-unread = 标记为未读
actions-menu-star = 加星标
actions-menu-unstar = 移除星标
actions-menu-mark-done = 标记为完成
actions-menu-move-to-inbox = 移到收件箱
actions-menu-move-to-trash = 移到废纸篓
actions-menu-delete-forever = 永久删除
actions-menu-report-spam = 报告垃圾邮件
actions-menu-open-in-gmail = 在 Gmail 中打开
actions-menu-find-from = 来自 { $address } 的邮件
actions-menu-find-with = 与 { $address } 的所有邮件
actions-menu-find-subject = 此主题的邮件

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = 正在首次载入 { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = 正在首次载入邮件…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
       *[other] { $n } 个对话
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = 重新启动
actions-menu-update = 更新
actions-menu-updating = 正在更新到 Nimbra { $version }…
# How much of the update was downloaded, in megabytes. { $size } is a number like 12.4.
actions-menu-downloaded = { $size } MB
actions-menu-checking = 正在检查 Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = 关闭
actions-menu-undo = 撤销
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = 已发送

# The composer's From menu.
actions-menu-edit-addresses = 编辑地址…

# The label picker.
actions-menu-search = 搜索
actions-menu-no-matches = 无匹配项
actions-menu-labels-need-account = 标签需要已连接的账户。
actions-menu-one-account = 请选择同一账户中的对话。
actions-menu-no-labels = 你还没有标签。
actions-menu-create-new = 新建…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = 收件箱
actions-menu-spam = 垃圾邮件
actions-menu-nowhere = 暂时没有可移到的位置。

actions-menu-copy = 拷贝
actions-menu-open-link = 打开链接
actions-menu-copy-link = 拷贝链接

# The composer's signature menu.
actions-menu-no-signature = 无签名
actions-menu-edit-signatures = 编辑签名…
actions-menu-reset-signature = 恢复已保存的签名
# A signature saved without a name.
actions-menu-untitled-signature = 未命名

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = 编辑…
actions-menu-new-folder-inside = 在其中新建文件夹…
actions-menu-delete-folder = 删除文件夹…
actions-menu-new-label-inside = 在其中新建标签…
actions-menu-delete-label = 删除标签…

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = 在边栏中显示
actions-menu-show-mailbox = 显示{ $name }
actions-menu-show-all-hidden = 全部显示
actions-menu-sidebar-settings = 边栏设置…
actions-menu-hide-from-sidebar = 从边栏中隐藏
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] 重置分类收件箱顺序
        [labels] 重置标签顺序
       *[other] 重置邮箱顺序
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] 清空垃圾邮件…
       *[trash] 清空废纸篓…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = 切换到阅读器视图
actions-menu-original = 切换到原始格式
actions-menu-translate = 翻译邮件
actions-menu-forward-attachment = 作为附件转发
actions-menu-print-conversation = 打印对话…
actions-menu-print-message = 打印此邮件…
actions-menu-print = 打印…
actions-menu-block-sender = 阻止发件人
actions-menu-unblock-sender = 取消阻止发件人
actions-menu-remind-if-no-reply = 无回复时提醒我…

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = 正在清空{ $name }…
actions-empty-already = { $name }已经是空的。
actions-emptied =
    { $n ->
       *[other] 已从{ $name }中永久删除 { $n } 封邮件。
    }
# Shown with the error that stopped it.
actions-empty-failed = 未能清空{ $name }
# { $email } is another account's address.
actions-empty-other-account = 要清空 { $email } 中的{ $name }，请打开该账户并在那里清空一次。

# Trash or Spam, as the sidebar names it.
actions-bin-spam = 垃圾邮件
actions-bin-trash = 废纸篓

# Deleting permanently.
actions-deleted-forever =
    { $n ->
       *[other] 已永久删除 { $n } 个对话。
    }
# { $email } is another account's address.
actions-delete-other-account = 要从 { $email } 中永久删除，请打开该账户并在那里删除一次。

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = 已丢弃 { $n } 个
actions-removed-many-trash = 已将 { $n } 个移到废纸篓
actions-removed-many-inbox = 已将 { $n } 个移到收件箱
actions-removed-many-spam = 已将 { $n } 个报告为垃圾邮件
actions-removed-many-restored = 已恢复 { $n } 个
actions-removed-many-done = 已将 { $n } 个标记为完成

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = 草稿已丢弃
actions-removed-trash = 已移到废纸篓
actions-removed-inbox = 已移到收件箱
actions-removed-spam = 已报告为垃圾邮件
actions-removed-restored = 已恢复
actions-removed-done = 已标记为完成

# The times offered when snoozing.
actions-snooze-later-today = 今天晚些时候
actions-snooze-in-three-hours = 三小时后
actions-snooze-tomorrow-morning = 明天早上
actions-snooze-this-weekend = 本周末
actions-snooze-next-week = 下周
actions-snooze-no-reply-three-days = 如果 3 天内无回复则提醒我
actions-snooze-no-reply-week = 如果一周内无回复则提醒我

# After snoozing. { $when } is the date and time it comes back ("Fri, Nov 21, 9:41 PM").
actions-snoozed-reminder = 如果无人回复，我会在 { $when } 将它带回
actions-snoozed-until = 已延后至 { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }。

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = 尚无回复
actions-woke-back = 延后结束
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }：{ $subject }

actions-account-offline = 此账户目前未连接。
actions-not-in-mailbox = 此对话已不在打开的邮箱中。

# Marking done what may be done already.
actions-marked-done = 已标记为完成。
actions-done-already =
    { $n ->
       *[other] 所选对话已完成。
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = 无
actions-swipe-done = 完成
actions-swipe-snooze = 延后
actions-swipe-trash = 废纸篓
actions-swipe-read = 已读
actions-swipe-star = 星标

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = 收件箱
actions-swipe-button-inbox-tip = 移到收件箱
actions-swipe-button-done = 完成
actions-swipe-button-done-tip = 标记为完成
actions-swipe-button-snooze = 延后
actions-swipe-button-snooze-tip = 延后
actions-swipe-button-delete = 删除
actions-swipe-button-delete-tip = 永久删除
actions-swipe-button-trash = 废纸篓
actions-swipe-button-trash-tip = 移到废纸篓
actions-swipe-button-read = 已读
actions-swipe-button-read-tip = 标记为已读
actions-swipe-button-unread = 未读
actions-swipe-button-unread-tip = 标记为未读
actions-swipe-button-star = 星标
actions-swipe-button-star-tip = 加星标
actions-swipe-button-unstar = 取消星标
actions-swipe-button-unstar-tip = 移除星标
actions-menu-send-now = 立即发送
