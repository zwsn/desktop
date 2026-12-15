# A row's right-click menu in the message list.

actions-menu-mark-read = Mark as read
actions-menu-mark-unread = Mark as unread
actions-menu-star = Star
actions-menu-unstar = Remove star
actions-menu-mark-done = Mark done
actions-menu-move-to-inbox = Move to inbox
actions-menu-move-to-trash = Move to trash
actions-menu-delete-forever = Delete permanently
actions-menu-report-spam = Report spam
actions-menu-open-in-gmail = Open in Gmail
# Find related mail (right-click a row): { $address } is the other person's address.
actions-menu-find-from = Mail from { $address }
actions-menu-find-with = All mail with { $address }
actions-menu-find-subject = Mail with this subject

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Loading { $service } for the first time…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Loading your mail for the first time…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } conversation
       *[other] { $n } conversations
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Restart
actions-menu-update = Update
actions-menu-updating = Updating to Nimbra { $version }…
# How much of the update was downloaded, in megabytes. { $size } is a number like 12.4.
actions-menu-downloaded = { $size } MB
actions-menu-checking = Checking Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Dismiss
actions-menu-undo = Undo
actions-menu-undo-key = { -mod }Z
# In the pill of a message being sent: send it without waiting out the Undo send delay.
actions-menu-send-now = Send now
# In the Undo pill once a message went.
actions-menu-sent = Sent

# The composer's From menu.
actions-menu-edit-addresses = Edit addresses…

# The label picker.
actions-menu-search = Search
actions-menu-no-matches = No matches
actions-menu-labels-need-account = Labels need a connected account.
actions-menu-one-account = Pick conversations from one account.
actions-menu-no-labels = You have no labels yet.
actions-menu-create-new = Create new…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Inbox
actions-menu-spam = Spam
actions-menu-nowhere = Nowhere to move this to yet.

actions-menu-copy = Copy
actions-menu-open-link = Open link
actions-menu-copy-link = Copy link

# The composer's signature menu.
actions-menu-no-signature = No signature
actions-menu-edit-signatures = Edit signatures…
actions-menu-reset-signature = Reset to saved signature
# A signature saved without a name.
actions-menu-untitled-signature = Untitled

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Edit…
actions-menu-new-folder-inside = New folder inside…
actions-menu-delete-folder = Delete folder…
actions-menu-new-label-inside = New label inside…
actions-menu-delete-label = Delete label…

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Show in sidebar
# The right-click menu of the sidebar's "4 hidden" row. { $name } is a mailbox ("Spam").
actions-menu-show-mailbox = Show { $name }
actions-menu-show-all-hidden = Show all
actions-menu-sidebar-settings = Sidebar settings…
actions-menu-hide-from-sidebar = Hide from sidebar
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Reset Split Inbox order
        [labels] Reset Labels order
       *[other] Reset Mailbox order
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Empty spam…
       *[trash] Empty trash…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Switch to reader view
actions-menu-original = Switch to original
actions-menu-translate = Translate email
actions-menu-forward-attachment = Forward as attachment
actions-menu-print-conversation = Print conversation…
actions-menu-print-message = Print this message…
actions-menu-print = Print…
actions-menu-block-sender = Block sender
actions-menu-unblock-sender = Unblock sender
actions-menu-remind-if-no-reply = Remind me if no reply…

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Emptying { $name }…
actions-empty-already = { $name } was already empty.
actions-emptied =
    { $n ->
        [one] Deleted { $n } message from { $name } permanently.
       *[other] Deleted { $n } messages from { $name } permanently.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } was not emptied
# { $email } is another account's address.
actions-empty-other-account = To empty { $name } in { $email }, open that account and empty it there once.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Trash

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Deleted { $n } conversation permanently.
       *[other] Deleted { $n } conversations permanently.
    }
# { $email } is another account's address.
actions-delete-other-account = To delete permanently from { $email }, open that account and delete there once.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } discarded
actions-removed-many-trash = { $n } moved to trash
actions-removed-many-inbox = { $n } moved to inbox
actions-removed-many-spam = { $n } reported as spam
actions-removed-many-restored = { $n } restored
actions-removed-many-done = { $n } marked done

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Draft discarded
actions-removed-trash = Moved to trash
actions-removed-inbox = Moved to inbox
actions-removed-spam = Reported as spam
actions-removed-restored = Restored
actions-removed-done = Marked done

# The times offered when snoozing.
actions-snooze-later-today = Later today
actions-snooze-in-three-hours = In three hours
actions-snooze-tomorrow-morning = Tomorrow morning
actions-snooze-this-weekend = This weekend
actions-snooze-next-week = Next week
actions-snooze-no-reply-three-days = Remind me if no reply in 3 days
actions-snooze-no-reply-week = Remind me if no reply in a week

# After snoozing. { $when } is the date and time it comes back ("Fri, Nov 21, 9:41 PM").
actions-snoozed-reminder = I’ll bring it back on { $when } if nobody replies
actions-snoozed-until = Snoozed until { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = No reply yet
actions-woke-back = Back from snooze
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = This account is not connected right now.
actions-not-in-mailbox = This conversation is no longer in the open mailbox.

# Marking done what may be done already.
actions-marked-done = Marked done.
actions-done-already =
    { $n ->
        [one] This conversation is done already.
       *[other] These conversations are done already.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = None
actions-swipe-done = Done
actions-swipe-snooze = Snooze
actions-swipe-trash = Trash
actions-swipe-read = Read
actions-swipe-star = Star

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Inbox
actions-swipe-button-inbox-tip = Move to inbox
actions-swipe-button-done = Done
actions-swipe-button-done-tip = Mark done
actions-swipe-button-snooze = Snooze
actions-swipe-button-snooze-tip = Snooze
actions-swipe-button-delete = Delete
actions-swipe-button-delete-tip = Delete forever
actions-swipe-button-trash = Trash
actions-swipe-button-trash-tip = Move to trash
actions-swipe-button-read = Read
actions-swipe-button-read-tip = Mark as read
actions-swipe-button-unread = Unread
actions-swipe-button-unread-tip = Mark as unread
actions-swipe-button-star = Star
actions-swipe-button-star-tip = Star
actions-swipe-button-unstar = Unstar
actions-swipe-button-unstar-tip = Remove star
