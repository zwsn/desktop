# Settings › General

settings-language = Language
settings-language-detail = Menus, settings and notices. System uses the language set on your { -device }.
settings-language-system = System

# The sections, in the sidebar and as each page's title.
settings-tab-general = General
settings-tab-accounts = Accounts
settings-tab-appearance = Appearance
settings-tab-reading = Reading
settings-tab-composing = Composing
settings-tab-notifications = Notifications
settings-tab-privacy = Privacy & Security
settings-tab-assistants = Assistants MCP
settings-tab-shortcuts = Shortcuts
settings-tab-about = About
settings-tab-diagnostics = Diagnostics

settings-cancel = Cancel

# Placeholders of Settings' fields: a new signature's name, the name mail goes out with
# (a sample person's name), an added address's name, and the shortcuts' search.
settings-signature-name-placeholder = Untitled
settings-address-name-placeholder = John Smith
settings-alias-name-placeholder = Name
settings-shortcuts-search = Search shortcuts

# Settings › Diagnostics

settings-diagnostics-detail = A report of how Nimbra is doing, to help with a problem such as an account that does not finish loading. It is made on this computer and goes nowhere until you send or copy it. Addresses, passwords and sign-ins are hidden, and none of your mail is in it.
settings-diagnostics-making = Making the report…
settings-diagnostics-email = Email to support
# { $address } is support's email address.
settings-diagnostics-emailed = A message to { $address } is open in the main window, with the report attached. Add what happened, then send it.
settings-diagnostics-copy = Copy
settings-diagnostics-copied = Copied. Paste it in a message to { $address } or in a report on GitHub.
settings-diagnostics-log = Show log file
settings-diagnostics-refresh = Refresh

# Settings › Privacy & Security › Blocked senders

settings-blocked = Blocked senders
settings-blocked-what = Their mail goes straight to the Blocked label, marked read, and never notifies.
settings-blocked-how = To block someone, open their message and choose Block sender in the ⋯ menu.
settings-blocked-none = No one is blocked
settings-blocked-unblock = Unblock
# Beside "Blocked senders" when no one is blocked (else the number).
settings-blocked-count-none = None

# A notice when the system refused to make Nimbra the default mail app.
settings-mail-app-not-made =
    { $os ->
        [macos] macOS did not make Nimbra the default mail app. Try again in a moment.
        [windows] Windows did not make Nimbra the default mail app. Try again in a moment.
       *[linux] Your system did not make Nimbra the default mail app. Try again in a moment.
    }

# The dialog before removing an account.
settings-sign-out = Sign out
# { $email } is the account's address.
settings-sign-out-title = Sign out of { $email }?
settings-sign-out-detail = Nimbra signs out of it and deletes its mail from this { -device }. Its mail on the server, and your other accounts, stay as they are.

# Settings › General

settings-login = Open Nimbra at login
settings-check-every = Check for new mail
# The choices of how often to check: "10 s", "1 min".
settings-seconds = { $n } s
settings-minutes = { $n } min
settings-save-to = Save attachments to
settings-save-downloads = Downloads
# The choice that picks a folder (before one is picked).
settings-save-other = Other…
settings-save-ask = Ask each time
# The button of the system's folder picker.
settings-save-choose = Choose
# { $folder } is the folder's name.
settings-save-ask-detail = Asks for each file, starting in { $folder }.
# Nimbra's icon in the tray (the menu bar on a Mac), and closing the window leaving it running.
settings-tray =
    { $os ->
        [macos] Show Nimbra in the menu bar
       *[other] Keep Nimbra in the tray
    }
settings-tray-detail =
    { $os ->
        [macos] Open Nimbra, check for mail or quit from its icon in the menu bar.
       *[other] Closing the window leaves Nimbra running in the tray, checking for mail and notifying you. Quit from the tray icon's menu.
    }
# Linux, on a desktop with no tray (GNOME without an extension).
settings-tray-none = Your desktop has no tray to keep Nimbra in, so closing the window quits Nimbra.
settings-auto-update = Update automatically
# What the update check does: where it looks differs (the Mac's feed is on nimbra.me,
# Windows' on Nimbra's GitHub releases, Linux's package source).
settings-auto-update-detail =
    { $os ->
        [macos] Checks nimbra.me for a new version every few hours, downloads it in the background, and asks you to restart. The check sends nothing but the request.
        [windows] Checks Nimbra's releases on GitHub for a new version every few hours, downloads it in the background, and asks you to restart. The check sends nothing but the request.
       *[linux] Checks nimbra.me for a new version every few hours and offers it. Your system installs it from Nimbra's package source, then you restart. The check sends nothing but the request.
    }
settings-mail-app = Default mail app
settings-mail-app-make-default = Make default

# Settings › Accounts

settings-account-add = Add account
settings-no-account = No account yet
settings-drag-to-reorder = Drag to reorder
# Tooltips of an account's photo.
settings-account-choose-picture = Choose a picture
settings-account-remove-picture = Remove picture
settings-account-sign-in-again = Sign in again
settings-account-sign-in-again-tip = Sign in with a new password or API key
# A Fastmail account's button, for a new API token.
settings-account-new-token = New token
settings-account-new-token-tip = Sign in with a new API token
settings-account-photo-sign-in-tip = To show your Microsoft photo
settings-account-photo-microsoft = Show your Microsoft photo
settings-account-photo-microsoft-detail = Click Sign in again above so Microsoft shares it. Until then, you can choose a picture of your own.
settings-account-photo-google = Show your Google photo
settings-account-photo-google-detail = Allow your basic profile once in your browser, with this same account.
settings-account-photo-allow = Allow
settings-account-photo-letter = A letter instead of your photo?
settings-account-photo-letter-detail = Google gives every app this picture. Your own needs the People API on in Nimbra's Google Cloud project.
settings-account-photo-check-again = Check again
settings-account-photo-none = Google has no photo for this account
settings-account-photo-none-detail = If you set one, your Workspace admin may be keeping it from apps.

# Settings › Appearance

settings-theme = Theme
settings-theme-system = System
settings-theme-light = Light
settings-theme-dark = Dark
settings-colors = Colors
# The sets of colours' names.
settings-colors-nimbra = Nimbra
settings-colors-mono = Mono
settings-colors-one = One
settings-colors-nord = Nord
settings-colors-jetbrains = JetBrains
settings-colors-meridian = Meridian
settings-colors-custom = Custom
settings-custom-start = Start from
settings-custom-start-detail = Copies a set's light and dark colors, to change from there
settings-custom-start-pick = Choose…
settings-custom-editing = Editing
settings-custom-editing-detail = The light and dark themes each have their own colors
settings-custom-background = Background
settings-custom-sidebar = Sidebar
settings-custom-sidebar-text = Sidebar text
settings-custom-icons = Sidebar icons
settings-custom-icons-detail = Folders and labels each in their own color, or all in the sidebar text's
settings-custom-icons-color = Multicolor
settings-custom-icons-plain = One color
settings-custom-text = Text
settings-custom-accent = Accent
settings-custom-gradient-end = Gradient end
settings-custom-alert = Delete & alerts
settings-custom-star = Stars & reminders
settings-custom-done = Done
settings-custom-hex-detail = A hex color, or one of these
settings-custom-low-contrast = Some text may be hard to read on its background
settings-custom-send = Send
settings-interface-size = Interface size
settings-interface-size-detail = Everything in Nimbra's windows ({ -alt }{ -mod }+ and { -alt }{ -mod }−)
settings-text-size = Mail text size
# { $size } is the size's name, in lowercase ("default").
settings-text-size-detail = The text of your emails: { $size } ({ -mod }+ and { -mod }−)
settings-app-icon = App Icon
settings-inbox-type = Inbox Type
settings-inbox-default = Default
settings-inbox-starred-first = Starred first
settings-reading-pane = Reading Pane
settings-pane-right = Right of list
settings-pane-no-split = No split
settings-density = Density
settings-density-default = Default
settings-density-comfortable = Comfortable
settings-density-compact = Compact
settings-subject-own-line = Subject on its own line
settings-subject-own-line-detail = In the message list, the start of the email goes under the subject.
# Settings › Appearance: which buttons a conversation's row in the list shows under the pointer.
settings-row-buttons = Buttons on a conversation, up to four
settings-row-button-done = Mark done
settings-row-button-snooze = Snooze
settings-row-button-remind = Remind me if no reply
settings-row-button-read = Mark as read or unread
settings-row-button-star = Star
settings-row-button-trash = Move to trash
settings-row-button-spam = Report spam
settings-newest-first = Newest message first
settings-newest-first-detail = Conversations open with the latest message at the top.
settings-pictures = Profile Pictures

# The mail text size's names, in Settings and over each message.
settings-text-size-small = Small
settings-text-size-default = Default
settings-text-size-medium = Medium
settings-text-size-large = Large
settings-text-size-extra-large = Extra large
settings-text-size-huge = Huge
settings-text-size-largest = Largest
# The popover's line and a notice: { $size } is the size's name ("Large text size").
settings-text-size-named = { $size } text size
settings-text-size-back-to-default = Back to Default

# The app icons' names (Settings › Appearance › App Icon).
settings-app-icon-nimbra = Nimbra
settings-app-icon-daybreak = Daybreak
settings-app-icon-borealis = Borealis
settings-app-icon-ember = Ember
settings-app-icon-tide = Tide
settings-app-icon-graphite = Graphite
settings-app-icon-paper = Paper
settings-app-icon-full-moon = Full Moon
settings-app-icon-synthwave = Synthwave
settings-app-icon-sakura = Sakura
settings-app-icon-spectrum = Spectrum
settings-app-icon-luxe = Luxe
settings-app-icon-detail = Shown in { -dock }, also while Nimbra is closed.

# Settings › Privacy & Security › Contacts and Profile Pictures

settings-contacts = Contacts
settings-apple-contacts = Apple Contacts
# The buttons under what went wrong with Apple Contacts.
settings-contacts-try-again = Try Again
settings-contacts-allow = Allow Access
settings-contacts-open-settings = Open System Settings
settings-encrypted-dns = Encrypted DNS
settings-encrypted-dns-detail = Picture lookups go to 1.1.1.1 over HTTPS.

# Settings › Reading

settings-mark-read = Mark as read
settings-mark-read-opened = When opened
settings-mark-read-after =
    { $n ->
        [one] After { $n } second
       *[other] After { $n } seconds
    }
settings-mark-read-manually = Manually
settings-original = Show original formatting
settings-original-detail = Press V to switch one message.
settings-images = Load remote images
settings-images-detail = Images can tell senders you opened their mail.
# A list of senders (email addresses) and domains whose remote images load although the switch above is off.
settings-images-from = Always load images from
settings-images-from-what = Their remote images load even with Load remote images off, when the email proves it comes from them.
settings-images-from-how = To add a sender or a domain, choose Always from under Load images in one of their emails.
settings-images-from-none = No one yet
settings-images-from-remove = Remove
settings-reader-images = Show images in reader mode
settings-reader-images-detail = Turn off for plain reading. An email with images can still show them.
settings-dark-emails = Darken emails in dark theme
settings-dark-emails-detail = Pictures keep their colours.

# Settings › Reading › Translation

settings-translate = Translation
settings-translate-enable = Translate emails
settings-translate-enable-detail = Language detection runs locally. Email text is only sent to the provider you configure below.
settings-translate-target = Target language
settings-translate-target-detail = Offers translation only when an email is in another language.
settings-translate-target-system = System language ({ $lang })
settings-translate-display = Display style
settings-translate-display-detail = You can still switch between original, translated, and bilingual on any email.
settings-translate-display-only = Translated only
settings-translate-display-bilingual = Bilingual
settings-translate-auto = Auto-translate other languages
settings-translate-auto-detail = Translates emails in other languages automatically when opened.
settings-translate-provider = Provider
settings-translate-provider-detail = OpenAI-compatible works with OpenAI, DeepSeek, local Ollama, or custom endpoints.
settings-translate-provider-openai = OpenAI-compatible
settings-translate-provider-deepl = DeepL
settings-translate-preset = Preset
settings-translate-preset-openai = OpenAI
settings-translate-preset-deepseek = DeepSeek
settings-translate-preset-ollama = Ollama (Local)
settings-translate-preset-custom = Custom
settings-translate-base-url = Base URL
settings-translate-model = Model
settings-translate-api-key = API key
settings-translate-api-key-detail = Stored encrypted in { -secrets }.
settings-translate-api-key-local = Optional for localhost endpoints such as Ollama.
settings-translate-key-openai = sk-...
settings-translate-key-deepl = DeepL API key
settings-translate-key-optional = Optional for localhost
settings-translate-deepl-plan = DeepL plan
settings-translate-deepl-free = Free
settings-translate-deepl-pro = Pro
settings-translate-connection = Connection
settings-translate-test = Test connection
settings-translate-testing = Testing translation provider…
settings-translate-testing-button = Testing…
settings-translate-test-detail = Sends a short sample sentence to verify your endpoint and key.
settings-translate-test-ok = Connected: { $sample }
settings-translate-clear-cache = Clear cache
settings-translate-cache-cleared = Translation cache cleared.
settings-translate-always-list = Always translate languages
settings-translate-never-list = Never translate languages

# Settings › Composing

settings-undo-send = Undo send
settings-undo-send-off = Off
settings-quote = Include the original in replies
settings-done-after-answer = Mark done after replying or forwarding
settings-done-after-answer-detail = Once it has been sent, the conversation leaves the inbox, as with Done.
settings-attachment-reminder = Attachment reminder
settings-attachment-reminder-detail = Before sending, asks when your message mentions an attachment but has none.
settings-send-from = Send new messages from
settings-send-from-detail = Used on All inboxes and for links from other apps. On a single account, its own address is used.

# Settings › Composing › Addresses

settings-addresses = Addresses
settings-addresses-no-account = Add an account to send from its other addresses.
settings-addresses-account = Account
settings-addresses-account-gmail = The addresses this account can send from, as Gmail lists them.
settings-addresses-account-jmap = The addresses this account can send from, as its server lists them, and any you add.
settings-addresses-account-other = Other addresses this account sends from. A reply goes out from the one its message was sent to.
settings-addresses-name = Your name
settings-addresses-name-detail = Mail from this address goes out with it, as in “John Smith <john@smith.com>”. Leave it empty to send the address alone.
# { $address } is where replies go.
settings-addresses-reply-to = Replies go to { $address }
# A pill beside an address that Gmail lists.
settings-addresses-from-gmail = From Gmail
# A pill: { $server } is the SMTP server Gmail sends the address's mail through.
settings-addresses-via = Via { $server }
# A pill: { $server } is the provider's name ("Fastmail").
settings-addresses-from-server = From { $server }
settings-addresses-gmail-default = New messages start from it, as in Gmail.
settings-addresses-remove = Remove address
settings-addresses-unaligned = Gmail sends it from its own servers, so some recipients may treat it as spam. In Gmail, send it through its own SMTP server, or add Gmail to its domain’s SPF and DKIM.
settings-addresses-add-gmail = Add an address
settings-addresses-add-gmail-detail = Gmail checks that it is yours first. Nimbra picks it up when it is ready.
settings-addresses-open-gmail = Open Gmail settings
settings-addresses-add = Add
# Under the card of addresses.
settings-addresses-caption-gmail = These come from Send mail as in Gmail and stay in step with it. Gmail sends from an address only once it has been confirmed there.
settings-addresses-caption-jmap = Add an address as an identity in your provider’s settings first. Nimbra picks it up when it is ready, and sends from a typed one only when an identity covers it.
settings-addresses-caption-other = Set the address up with your mail provider first. Nimbra sends from it through this account’s server, and a server that does not know it may refuse the message or send it from your own address.
# Why an address typed in could not be added.
settings-addresses-not-an-address = That is not an email address.
settings-addresses-own-address = That is the account’s own address.
settings-addresses-already-there = That address is already there.

# Settings › Composing › Signatures

settings-signatures = Signatures
settings-signatures-by-address = Signatures by address
settings-signature-gmail-own = Gmail has a signature for this address. Use it as the account’s default.
settings-signature-use-gmail = Use Gmail’s
settings-signature-use-gmail-tip = Adds the signature Gmail has for this address
settings-signature-account-default = Account default
settings-signature-none = No signature
settings-signatures-no-account = Add an account to give it signatures.
settings-signatures-account = Each account has its signatures, and any shared with all.
# A notice: { $n } is how many signatures an account can have.
settings-signature-limit = An account can have { $n } signatures.
settings-signature-new = New signature
# Beside the default signature, and its badge.
settings-signature-default = Default
settings-signature-make-default = Make default
settings-signature-none-detail-empty = Messages from this account have no signature. Make one with New signature.
settings-signature-none-detail = Messages from this account start without a signature. Pick one in the composer whenever you want one.
settings-signature-shared = Use in every account
settings-signature-shared-detail = The same signature in all your accounts. A change here shows in every one.
# Over the signature's name field (shown in capitals).
settings-signature-name = Name
settings-signature-delete = Delete signature
# The editor's three forms.
settings-signature-text = Text
settings-signature-html = HTML
settings-signature-preview = Preview
settings-signature-text-hint = Formatted like a message: { -mod }B, { -mod }I, { -mod }U and { -mod }K for links.
settings-signature-html-hint = Scripts, forms and unsafe links are taken out as it is saved.
settings-signature-preview-hint = Images are kept on this { -device }.
settings-signature-refresh-images = Refresh images
settings-signature-html-only = This signature has HTML the text editor can't keep. Edit it in HTML.
settings-signature-edit-html = Edit in HTML
settings-signature-empty = This signature is empty.
settings-signature-placeholder = Write your signature…

# The dialog before deleting a signature. { $name } is its name.
settings-signature-delete-title = Delete “{ $name }”?
settings-signature-delete-shared = It is shared, so every account loses it. Messages already sent and drafts keep it as they are.
settings-signature-delete-detail = New messages can no longer use it. Messages already sent and drafts keep it as they are.
settings-signature-delete-confirm = Delete

# Settings › Shortcuts
# { $preset } is a set of keys to start from, named after an app: Nimbra, Gmail, Apple
# Mail or Outlook.

settings-shortcuts-keys-like = Keys like
# Under "Keys like": how many shortcuts were changed from the preset's.
settings-shortcuts-changed-from =
    { $n ->
        [one] One changed from { $preset }’s
       *[other] { $n } changed from { $preset }’s
    }
# The dialog before putting every shortcut back.
settings-shortcuts-reset-title = Reset all shortcuts?
settings-shortcuts-reset-confirm = Reset
settings-shortcuts-reset-own =
    { $n ->
        [one] The one shortcut you changed goes back to its own keys.
       *[other] The { $n } shortcuts you changed go back to their own keys.
    }
settings-shortcuts-reset-to =
    { $n ->
        [one] The one shortcut you changed goes back to { $preset }’s keys.
       *[other] The { $n } shortcuts you changed go back to { $preset }’s keys.
    }
# The dialog before taking another preset's keys over keys changed by hand.
settings-shortcuts-preset-title = Use { $preset }’s shortcuts?
settings-shortcuts-preset-confirm = Use { $preset }’s
settings-shortcuts-preset-detail =
    { $n ->
        [one] The one shortcut you changed takes { $preset }’s keys too.
       *[other] The { $n } shortcuts you changed take { $preset }’s keys too.
    }

# Settings › Notifications

settings-notify = Notify me about new mail
# Under a switch the system's settings keep from working.
settings-notifications-blocked = Turned off for Nimbra in { -notification-settings }.
# Setup in the macOS Notifications pane. Allow Notifications is the system switch.
settings-notification-send-test = Send test
settings-notification-testing = Waiting for the system…
settings-notification-failed = Couldn’t send a notification. Check your system settings.
settings-guide-ask = Allow new mail alerts
settings-guide-ask-detail = Your { -device } will ask if Nimbra can send you notifications.
settings-guide-allow = Request permission
settings-guide-prompt = Waiting for permission
settings-guide-prompt-detail = Choose Allow in the { -os } notification request.
settings-guide-checking = Checking notification settings…
settings-guide-bundle = Open Nimbra.app to set up notifications.
settings-guide-unavailable = Couldn’t access notification settings
settings-guide-manual = Open System Settings › Notifications › Nimbra, then return here.
settings-guide-blocked = Notifications are off for Nimbra on this { -device }
settings-guide-still-blocked = Notifications are still off in System Settings
settings-guide-still-quiet = Banners are still off in System Settings
settings-guide-allow-detail = In System Settings › Notifications › Nimbra, turn on Allow Notifications. Return here to test.
settings-guide-quiet = Banners are off
settings-guide-banner-detail = In System Settings › Notifications › Nimbra, choose Banners or Alerts. Return here to test.
settings-guide-open = Open System Settings
settings-guide-check = Check again
settings-guide-ready = Notifications are allowed
settings-guide-sample = This is a test notification from Nimbra.
settings-guide-test-detail = Send a test banner without using any of your mail.
settings-guide-confirm = Did you see the test banner?
settings-guide-seen = Yes, I saw it
settings-guide-not-seen = No
settings-guide-done = Notifications are working
settings-guide-missing = Check Focus and banner settings
settings-guide-focus = In Control Center, check whether Focus is silencing Nimbra. In System Settings › Notifications › Nimbra, choose Banners or Alerts. Then try again.
settings-notify-about = Notify about
settings-notify-inbox = Inbox
settings-notify-all-folders = All folders
settings-notify-all-folders-detail = Your own folders and labels too. Never Spam, Trash or Sent.
settings-sound = Play a sound
settings-sound-hear = Hear it
settings-notification-pictures = Show sender pictures
# The group of switches for the buttons on a new mail's notification.
settings-notification-buttons = Notification buttons
settings-badge = Badge app icon
settings-badge-counts = Badge counts

# Settings › Privacy & Security

settings-mail-here = Mail on this { -device }
settings-keep-mail = Keep mail on this { -device } for
settings-keep-mail-every = For every account. An account can have its own on its page in Accounts.
# How far back mail is kept.
settings-keep-months =
    { $n ->
        [one] { $n } month
       *[other] { $n } months
    }
settings-keep-years =
    { $n ->
        [one] { $n } year
       *[other] { $n } years
    }
settings-keep-everything = Everything
settings-clear = Clear mail kept on this { -device }
settings-clear-detail = Your mail stays on the server and downloads again as needed.
settings-clear-detail-contacts = Your mail stays on the server and downloads again as needed. What Nimbra keeps from Apple Contacts is deleted too, and Apple Contacts is turned off.
settings-clear-button = Clear
# Privacy's Clear: every account's mail.
settings-clear-all-button = Clear all
# The Clear button once clicked, asking for a second click.
settings-clear-armed = Click again to clear
# Every account's mail on this device. { $size } is a size such as "4.8 GB".
settings-used = Used on this { -device }
# { $messages } is settings-messages; { $accounts } is how many accounts.
settings-used-detail =
    { $accounts ->
        [one] { $messages } in 1 account
       *[other] { $messages } across { $accounts } accounts
    }
# How many messages are kept. { $count } is the number, written for the language.
settings-messages =
    { $n ->
        [one] { $count } message
       *[other] { $count } messages
    }
# The storage bar's key. { $size }, { $free } and { $total } are sizes such as "4.8 GB".
settings-storage-nimbra = Nimbra · { $size }
settings-storage-this-account = This account · { $size }
settings-storage-other-accounts = Other accounts · { $size }
settings-storage-other-apps = Other apps · { $size }
settings-storage-free = Free · { $free } of { $total }
settings-usage-counts = Anonymous usage counts
settings-usage-counts-detail = Each launch sends one count with the app and { -os } versions: no ID, no address, nothing about your mail. It tells us how many people use Nimbra.
# What Nimbra does to keep mail private, under the settings.
settings-fact-encrypted = Encrypted on disk
settings-fact-encrypted-detail =
    { $os ->
        [macos] Mail on this { -device } is locked with a key kept only in your Keychain.
        [windows] Mail on this { -device } is locked with a key kept only in Windows Credential Manager.
       *[linux] Mail on this { -device } is locked with a key kept only in your login keyring.
    }
settings-fact-sign-ins =
    { $os ->
        [macos] Sign-ins in the Keychain
        [windows] Sign-ins in Credential Manager
       *[linux] Sign-ins in the keyring
    }
settings-fact-sign-ins-detail = Passwords and sign-ins are never written to a file.
settings-fact-scopes = Only what it needs
settings-fact-scopes-detail = Nimbra asks to read, organise and send. Deleting forever asks once.
settings-fact-safe = Mail is shown safely
settings-fact-safe-detail = Scripts never run and links open in your browser. Remote images, which can tell senders you opened their mail, are your choice in Settings › Reading.
settings-shortcuts-how = Click a shortcut to change it. Esc cancels.
settings-shortcuts-search-clear = Clear
settings-shortcuts-no-match = No matching shortcuts
# { $query } is what was typed in the search.
settings-shortcuts-no-match-detail = Nothing is called “{ $query }”. Try another word.
settings-shortcuts-reset-all = Reset all shortcuts
# In a shortcut's field while its new key is typed.
settings-shortcuts-type = Type a shortcut
settings-shortcuts-no-key = No key
# The tooltip of a shortcut's reset button (its own keys follow).
settings-shortcuts-reset-one = Reset
settings-shortcuts-replace = Replace
# The actions that have a key typed: { $one } and { $two } are their names.
settings-shortcuts-two = { $one } and { $two }
settings-shortcuts-more = { $one }, { $two } and { $n } more
# { $key } is the keys, { $names } the actions that have them.
settings-shortcuts-take-back = Its keys ({ $key }) are used by { $names } now. Take them back?
settings-shortcuts-replace-question = { $key } is used by { $names }. Replace it?
# A key typed for an action that needs a modifier.
settings-shortcuts-needs-chord =
    { $os ->
        [macos] Use a key with ⌘ or ⌃ here, so it never types into your message.
       *[other] Use a key with Ctrl here, so it never types into your message.
    }
# { $key } is the key typed, { $name } what it does already.
settings-shortcuts-fixed = { $key } is { $name }, which can't be changed.

# Settings › About

# { $version } is Nimbra's version ("1.2.0").
settings-about-version = Version { $version }
# { $status } is what the last check for a new version found.
settings-about-version-status = Version { $version } · { $status }
settings-about-restart = Restart to update
settings-about-update-now = Update now
settings-about-updating = Updating…
settings-about-check = Check for updates
settings-about-checking = Checking…
settings-about-website = Visit website
settings-about-privacy = Privacy
settings-about-terms = Terms

# Settings › Appearance › Profile Pictures: where sender pictures come from.
settings-source-apple-detail = The photo on a person's card in your contacts. Read on this { -device } and never sent anywhere.
settings-source-business = Business Logos
settings-source-business-detail = A company's own logo, only on mail proven to come from it.
settings-source-gravatar = Gravatar
settings-source-gravatar-detail = The picture people set on Gravatar. Gravatar gets a hash of their address, which can be matched to it, and your IP address.
settings-source-website = Website Icons
settings-source-website-detail = The icon of the sender's company website. That website sees your IP address.
settings-source-google = Google Icons
settings-source-google-detail = The same icon as Google keeps it, for websites that turn apps away. Google sees the sender's domain and your IP address.
# A picture in a signature's preview not downloaded yet; { $alt } is its description.
settings-signature-image = Image
settings-signature-image-alt = Image: { $alt }

# Settings › Accounts › an account's page (its pencil button).
settings-account-edit = Edit account
# What the user calls the account, shown in the sidebar instead of its address.
settings-account-nickname = Name
settings-account-nickname-detail = Shown in the sidebar instead of the address. Never sent.
settings-account-color = Color
settings-account-color-detail = Tints what is selected in the sidebar while this account is shown.
# The group title above signing in again.
settings-account-sign-in = Sign-in
settings-account-change-servers = Change servers
# { $incoming } and { $outgoing } are the account's IMAP and SMTP server names.
settings-account-servers-detail = Incoming { $incoming }, outgoing { $outgoing }. Change them or the password: Nimbra checks them before keeping them.
settings-account-token-detail = Signs in with an API token from Fastmail. Make a new one if the old one stopped working.
settings-account-password-detail = Signs in with its password or an API key.
settings-account-sign-in-microsoft = Signs in with Microsoft, in your browser.
settings-account-sign-in-google = Signs in with Google, in your browser.
# The group title above the account's mail on this device.
settings-account-storage = Storage
settings-account-storage-here = On this { -device }
# { $messages } is settings-messages; { $date } a month and year, such as "January 2025".
settings-account-storage-detail = { $messages }, kept since { $date }
settings-account-storage-nothing = Nothing kept yet
settings-account-clear = Clear this account’s mail
# { $size } is how much it frees, such as "1.2 GB".
settings-account-clear-detail = Frees about { $size }. Its mail stays on the server and downloads again as needed. The account stays signed in.

## Assistants: apps like Claude or Cursor that use Nimbra through MCP.

settings-assistants-loading = Loading…
settings-assistants-on = Let assistants use Nimbra
settings-assistants-on-detail = Claude, Cursor and other apps that speak MCP can reach the accounts you allow below. Nothing is shared until you choose an account’s level.
settings-assistants-accounts = Accounts
settings-assistants-live = Using Nimbra now
settings-assistants-off = Off
settings-assistants-read = Read
settings-assistants-triage = Triage
settings-assistants-drafts = Drafts
settings-assistants-send = Send
settings-assistants-off-detail = Assistants can’t see this account.
settings-assistants-read-detail = Assistants can search and read its mail and attachments.
settings-assistants-triage-detail = Also archive, trash, star and mark mail read or unread.
settings-assistants-drafts-detail = Also write drafts. They are only saved in Drafts.
settings-assistants-send-detail = Also ask to send a draft. Nimbra shows you each message, and only your yes sends it.
settings-assistants-connect-title = Connect an assistant
settings-assistants-claude-code = Run this once in a terminal to add Nimbra to Claude Code.
settings-assistants-copy = Copy
settings-assistants-copied = Copied. Paste it where the assistant asks for it.
settings-assistants-connect = Connect
settings-assistants-disconnect = Disconnect
settings-assistants-connected = { $name } is connected to Nimbra.
settings-assistants-not-connected = Adds Nimbra to { $name }’s settings.
settings-assistants-not-installed = { $name } isn’t set up on this computer yet.
settings-assistants-restart-app = Connected. Restart the app to see Nimbra in it.
settings-assistants-removed = Disconnected.
settings-assistants-status-connected = Connected
settings-assistants-status-ready = Not connected
settings-assistants-status-missing = Not installed
settings-assistants-other = Another app
settings-assistants-other-detail = For any app that runs a local MCP server, give it this command.
settings-assistants-clients = Assistants you answered
settings-assistants-allowed = Allowed
settings-assistants-refused = Not allowed
settings-assistants-forget = Forget
settings-assistants-activity = Recent activity
settings-assistants-activity-all = All activity
settings-assistants-clear = Clear activity
settings-assistants-clear-detail = Removes the record of what assistants did. It doesn’t undo anything they did.
settings-assistants-clear-button = Clear
settings-assistants-clear-armed = Click again to clear
# { $name } is the assistant, such as "Claude".
settings-assistants-did-accounts = { $name } looked at your accounts
settings-assistants-did-mailboxes = { $name } listed mailboxes
settings-assistants-did-list = { $name } listed threads
settings-assistants-did-search = { $name } searched your mail
settings-assistants-did-read = { $name } read a thread
settings-assistants-did-attachments = { $name } looked at attachments
settings-assistants-did-change = { $name } organised threads
settings-assistants-did-draft = { $name } wrote a draft
settings-assistants-did-edit-draft = { $name } edited a draft
settings-assistants-did-delete-draft = { $name } deleted a draft
settings-assistants-did-send = { $name } asked to send a draft
settings-assistants-no-activity = Nothing yet.
settings-assistants-was-refused = Refused
settings-assistants-failed = Failed
settings-assistants-facts = Privacy and safety
settings-assistants-fact-provider-title = Your mail goes to the assistant’s provider
settings-assistants-fact-provider = Mail an assistant reads is handled under that provider’s terms. Nimbra never trains on your mail.
settings-assistants-fact-send-title = You approve every message
settings-assistants-fact-send = Nothing is sent without your yes in Nimbra, and you can still undo it for a few seconds after.
settings-assistants-fact-never-title = Some things stay off limits
settings-assistants-fact-never = Assistants can never delete mail for good, change filters or settings, or see your sign-ins.
settings-assistants-fact-injection-title = Mail can carry instructions
settings-assistants-fact-injection = An email can try to give an assistant instructions. Give each account only the level it needs.

## Appearance › Sidebar: which mailboxes the sidebar shows.

settings-sidebar = Sidebar
settings-sidebar-inbox-stays = With one account, this is the way to your inbox, so it stays.
settings-sidebar-hidden-row = Show a row for hidden mailboxes
settings-sidebar-hidden-row-detail = Ends a section with “4 hidden”, to show them for now. Off, turn them back on here.
settings-smime = S/MIME
settings-smime-certificate = Certificate
settings-smime-certificate-detail = Sign your mail and read mail encrypted for you. Import your certificate as a .p12 or .pfx file.
settings-smime-import = Import…
settings-smime-import-prompt = Import
settings-smime-import-button = Import
settings-smime-cancel = Cancel
settings-smime-password = Password for { $file }
settings-smime-password-detail = The password the file was exported with. Nimbra keeps the certificate in { -secrets }, never the file or its password.
settings-smime-password-placeholder = Password
settings-smime-issued = Issued by { $issuer }, valid until { $date }
settings-smime-remove = Remove
settings-smime-remove-ask = Remove the certificate for { $address }?
settings-smime-remove-detail = Mail encrypted for it won’t open on this { -device } until you import it again.
settings-smime-sign = Sign new messages
settings-smime-sign-detail = Recipients can see the message is from you and hasn’t changed.
settings-smime-encrypt = Encrypt new messages
settings-smime-encrypt-detail = Only recipients with a certificate can read them. Nimbra has a recipient’s certificate once they send you signed mail.
settings-smime-unreadable = That file couldn’t be read.
settings-smime-wrong-password = That password doesn’t open the file.
settings-smime-no-key = The file has a certificate but no private key. Export it again with its key.
settings-smime-not-for-mail = This certificate isn’t for signing or encrypting mail.
settings-smime-not-for-address = This certificate is for another address than this account’s.
settings-smime-expired = This certificate has expired.
settings-smime-keychain = The certificate couldn’t be saved in { -secrets }.
