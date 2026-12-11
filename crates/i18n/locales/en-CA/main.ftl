## Vestige — English (Canada)
## Every message here must also exist in fr-CA/main.ftl (checked by tests).

## Shared fragments

date-unknown = date unknown
list-and-more = { $items } and { $count } more

## Score levels

level-low = Low
level-medium = Medium
level-high = High

## Score factors

factor-exposed-data = Exposed data types
factor-exposed-password = Exposed password
factor-recency = Recent leaks
factor-breach-count = Number of leaks
factor-public-profiles = Public profiles

factor-exposed-data-help = The kinds of personal data found in leaks. Passwords, financial and ID data weigh the most.
factor-exposed-password-help = Whether a password you checked is in known leak lists. Only a tiny part of a scrambled fingerprint of it leaves your computer, never the password.
factor-recency-help = Recent leaks count more: their data is fresher and more useful to scammers.
factor-breach-count-help = Each leak your email is in adds points, each additional one a little less. Leak lists circulate among scammers for years.
factor-public-profiles-help = Public profiles that the username check found under your usernames.

note-factor-capped = Counted up to the { $cap }-point maximum for this factor.
note-total-capped = The score is capped at 100.

## Unverified breaches (always shown, counted at half weight)

breach-unverified = { $name } (unverified)
note-unverified-breach = This leak is not verified, so it counts at half weight.
note-unverified-only = This finding only comes from unverified leaks, so it counts at half weight.

## Score reasons: exposed data types

reason-data-passwords =
    A password, password hint or security answer linked to your email leaked in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). Attackers try leaked passwords on other sites.
reason-data-financial =
    Payment or banking details were exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). They can be used for fraud.
reason-data-government-id =
    A government ID number (such as a SIN, passport or driver’s licence) was exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). It is a key ingredient of identity theft.
reason-data-sensitive = Private information, such as health details or private messages, was exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). It can be used for blackmail or targeted scams.
reason-data-phone =
    Your phone number was exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). Expect scam calls and texts.
reason-data-address =
    Your home address was exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). It makes scams more convincing and can enable mail fraud.
reason-data-birth-date =
    Your date of birth was exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). It is often used to verify identity.
reason-data-name =
    Your name was exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). It makes phishing emails more personal and believable.
reason-data-username =
    A username of yours was exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). It can link your accounts across sites.
reason-data-location =
    Your internet address or location was exposed in { $count ->
        [one] one leak
       *[other] { $count } leaks
    } ({ $breaches }). It reveals roughly where you are.

## Score reasons: password check (Pwned Passwords)

reason-password-exposed =
    A password you checked appears { $count ->
        [one] once
       *[other] { $countText } times
    } in known leak lists. Stop using it everywhere.
reason-password-common =
    A password you checked appears { $countText } times in known leak lists: it is one of the first passwords attackers try. Stop using it everywhere.

## Score reasons: breach age and count

reason-recent-under-1-year = The { $breach } leak ({ $date }) is less than a year old. Fresh data is the most useful to scammers.
reason-recent-1-to-2-years = The { $breach } leak ({ $date }) is 1 to 2 years old. The data is still fresh enough to be used.
reason-recent-2-to-4-years = The { $breach } leak ({ $date }) is 2 to 4 years old. Some of the data may still be accurate.
reason-recent-4-to-8-years = The { $breach } leak ({ $date }) is 4 to 8 years old. Older data matters less, but it still circulates.
reason-breach-listed = Your email is in the { $breach } leak ({ $date }).

## Score reasons: public profiles (step 4)

reason-profile-public = A public profile matching your username was found on { $site }.
reason-profile-sensitive = A public profile on { $site } may reveal sensitive information about you.

## App shell

loading = Loading…
skip-link = Skip to main content
preview-banner = Browser preview: nothing is saved and no lookup is made.
test-data-banner = Test data folder: this window does not use your real Vestige data.
webview-notice-title = About the window’s web engine (WebView2)
webview-notice-body = Vestige draws its window with Microsoft Edge WebView2, a part of Windows. Vestige sends nothing to Microsoft and gives WebView2 nothing to send. But WebView2 is made by Microsoft. It can send its own diagnostic data to Microsoft, depending on your Windows settings.
webview-notice-tip = Tip, if you want: in Windows, open Settings > Privacy & security > Diagnostics & feedback. Turn off optional diagnostic data. Then only the required data is sent.
webview-notice-dismiss = Got it
error-save = Something went wrong while saving. Please try again.
error-load = Something could not be loaded from local storage. Close Vestige and open it again; if it keeps happening, your results may be incomplete on this screen.
error-dismiss = Dismiss
lang-label = Language
lang-fr = Français
lang-en = English
theme-label = Theme
theme-dark = Dark
theme-light = Light

## Consent (first launch)

consent-title = Before you start
consent-intro = Vestige helps you check your own online exposure: data leaks that include your email, whether a password you use has leaked, and public profiles that use your usernames.
consent-own-only = Use it only for yourself. Looking up other people without their consent can be illegal and goes against the purpose of this tool.
consent-local = Everything stays on this computer, encrypted. No account, no tracking. Vestige only contacts lookup services when you start a check.
consent-checkbox = This is my own data. I will only check information that belongs to me.
consent-continue = Continue

## First-run walkthrough

walkthrough-1-title = Welcome to Vestige
walkthrough-1-body = See where your personal information has leaked, and get a clear plan to reduce your exposure.
walkthrough-2-title = What you enter
walkthrough-2-body = Your email addresses, your usernames and, if you want, a password to check. The password is never saved.
walkthrough-3-title = What leaves your computer
walkthrough-3-body = A check sends each email address to XposedOrNot to look up leaks. For a password, only the first 5 characters of its fingerprint are sent, never the password. The username check is separate and optional. It asks a few hundred websites if a public profile exists under your username. Each of those sites sees the request. Your results stay on this computer, encrypted.
walkthrough-4-title = Your score and your plan
walkthrough-4-body = You get a score from 0 to 100 that explains every point, and numbered steps to reduce your exposure.

## Navigation

nav-label = Main navigation
nav-menu = Menu
nav-settings = Settings
nav-group-check = Check
nav-group-tools = Tools

## Dashboard

dashboard-new-scan = Check my exposure
card-score-title = Risk score
card-score-empty = No score yet
card-summary-title = Report summary
card-key-exposures = Key exposures
card-profiles-title = Profiles found

## Storage problems

storage-error-title = Your Vestige data can’t be opened
storage-error-key-missing = The key that unlocks your data is missing from Windows Credential Manager. The data can’t be opened without it.
storage-error-key-missing-linux = The key that unlocks your data is missing from your keyring (Secret Service, such as GNOME Keyring or KWallet). The data can’t be opened without it.
storage-error-wrong-key = The encryption key in Windows Credential Manager does not match your data.
storage-error-wrong-key-linux = The encryption key in your keyring (Secret Service) does not match your data.
storage-error-keychain = Vestige could not use Windows Credential Manager, where it keeps its encryption key.
storage-error-keychain-linux = Vestige could not reach a keyring service (Secret Service), where it keeps its encryption key on Linux. Start your desktop’s keyring (GNOME Keyring or KWallet), or log in to a desktop session, then try again. Vestige never keeps the key in a plain file.
storage-error-too-new = Your data was created by a newer version of Vestige. Please update the app.
storage-error-other = Vestige could not open its data folder.
storage-error-help = Nothing has been deleted.

## Score gauge and levels

level-badge-low = Low risk
level-badge-medium = Medium risk
level-badge-high = High risk
gauge-label = Risk score: { $score } out of 100, { $level }.

## Dashboard, empty states

dashboard-view-plan = View action plan
plan-eyebrow = Action plan
plan-title = Reduce your exposure, step by step
plan-empty = Your action plan will appear here after your first check.
history-empty = No past results yet. Each exposure check and each username check adds an entry here.
action-resolved = Resolved

## Settings

settings-appearance = Appearance
settings-theme-help = Dark is the default.
settings-language-help = Vestige is fully available in French and English.
settings-privacy = Privacy and storage
settings-encrypted = Your data is stored only on this computer, in an encrypted database ({ $cipher }).
settings-key-location = The encryption key is kept in Windows Credential Manager, never in a file.
settings-key-location-linux = The encryption key is kept in your keyring (Secret Service: GNOME Keyring or KWallet), never in a file.
settings-no-telemetry = No account and no telemetry. Vestige only contacts lookup services when you start a check.
settings-data = Your data
settings-delete-all = Delete all my data
settings-delete-all-body = It removes all that Vestige keeps here. That means your profile, results, past checks, saved lookups and settings. It also removes its two keys from Windows Credential Manager.
settings-delete-all-body-linux = It removes all that Vestige keeps here. That means your profile, results, past checks, saved lookups and settings. It also removes its two keys from your keyring (Secret Service).
settings-about = About
settings-version = Version { $version }
settings-license = Free and open-source software, licensed Apache-2.0.
settings-created-by = Created by infamous404.
settings-font-credit = Inter typeface © The Inter Project Authors, SIL Open Font License 1.1.

## Design preview (development builds only)

nav-design-preview = Design preview
design-preview-note = Fake data, development builds only. Not shown in released versions.

## Storage recovery

storage-error-in-use = Vestige is already open in another window. Close the other window, then try again.
storage-reset-title = Start fresh
storage-reset-body = If you no longer need the old data, Vestige can delete it with its key. Then it starts again with an empty database. This can’t be undone.
storage-reset-confirm = I understand that my Vestige data on this computer will be deleted.
storage-reset-button = Delete the old data and start fresh
storage-reset-failed = The data could not be reset. Close Vestige and try again.

## Report summary (templates; the rules live in vestige-core::report)

summary-no-breaches = None of the email addresses you checked appear in known leaks.
summary-unchecked = { $count ->
        [one] One email address could not be checked yet, so this summary is incomplete.
       *[other] { $countText } email addresses could not be checked yet, so this summary is incomplete.
    }
summary-breaches = Your email addresses appear in { $count ->
        [one] one known leak
       *[other] { $count } known leaks
    }.
summary-unverified = { $count ->
        [one] One of them is unverified and counts at half weight.
       *[other] { $count } of them are unverified and count at half weight.
    }
summary-kinds = { $count ->
        [one] One kind of personal data was exposed: { $examples }.
       *[other] { $count } kinds of personal data were exposed, including { $examples }.
    }
summary-email-only = Only your email address was exposed.
summary-password-exposed = A password you checked appears { $countText } times in leak lists. Change it everywhere you use it.
summary-password-clean = The password you checked was not found in known leak lists.
summary-recent-under-1-year = The most recent leak, { $breach } ({ $date }), is less than a year old.
summary-recent-1-to-2-years = The most recent leak, { $breach } ({ $date }), is 1 to 2 years old.
summary-risks = This combination makes { $risks } more likely.
list-last = { $first } and { $last }

risk-account-takeover = account takeover
risk-identity-theft = identity theft
risk-fraud = financial fraud
risk-blackmail = blackmail
risk-phishing = phishing

kind-passwords = passwords
kind-financial = financial data
kind-government-id = government ID numbers
kind-sensitive = sensitive personal information
kind-phone = phone numbers
kind-address = home addresses
kind-birth-date = dates of birth
kind-name = names
kind-username = usernames
kind-location = internet addresses or locations

key-exposure-password = A leaked password appears { $countText } times in leak lists.
key-exposure-passwords = Passwords or security answers exposed in { $breaches }.
key-exposure-financial = Payment or banking details exposed in { $breaches }.
key-exposure-government-id = Government ID number exposed in { $breaches }.
key-exposure-sensitive = Sensitive personal information exposed in { $breaches }.
key-exposure-phone = Phone number exposed in { $breaches }.
key-exposure-address = Home address exposed in { $breaches }.
key-exposure-birth-date = Date of birth exposed in { $breaches }.
key-exposure-name = Name exposed in { $breaches }.
key-exposure-username = Username exposed in { $breaches }.
key-exposure-location = Internet address or location exposed in { $breaches }.
key-exposure-recent = Recent leak: { $breach } ({ $date }).
key-exposures-none = No key exposures.
key-exposure-profile = A public profile on { $site } matches your username.
key-exposure-profile-sensitive = A profile on { $site }, a sensitive site, matches your username.
summary-emails-not-checked = Your email addresses have not been checked yet: use “Check” on Home.
summary-profiles-found = { $count ->
        [one] Your usernames match one public profile.
       *[other] Your usernames match { $countText } public profiles.
    }
summary-profiles-found-sensitive = { $count ->
        [one] Your usernames match one public profile, on a sensitive site.
       *[other] Your usernames match { $countText } public profiles, { $sensitive ->
            [one] one of them on a sensitive site
           *[other] { $sensitiveText } of them on sensitive sites
        }.
    }
summary-profiles-none = No public profile was found for your usernames on the sites checked.
summary-profiles-none-confirmed = No public profile was confirmed for your usernames.
summary-profiles-uncertain = { $count ->
        [one] One site could not be checked reliably: it counts neither as found nor as clean.
       *[other] { $countText } sites could not be checked reliably: they count neither as found nor as clean.
    }
summary-profiles-incomplete = The username check was stopped before the end, so some sites were not checked.

## Profile and exposure check

profile-email-placeholder = name@example.com
profile-add = Add
profile-remove = Remove { $item }
profile-username-placeholder = sample_user
profile-password-help = Never saved. Only a tiny part of a scrambled fingerprint of it leaves your computer, never the password.
error-invalid-email = This email address is not valid.
error-invalid-username = A username is 1 to 64 characters, without spaces.
error-already-added = It is already in your profile.
error-profile-full = Your profile is full (10 at most). Vestige checks one person: remove an entry to add another.
error-no-emails = Add an email address first.
error-scan-in-progress = A check is already running.
error-storage = Local storage is unavailable.
error-internal = Something went wrong. Please try again.
scan-running = Checking…
scan-running-body = Checking { $count ->
        [one] one email address
       *[other] { $count } email addresses
    } with XposedOrNot. This can take a few seconds.
scan-checked-at = Checked { $when }
offline-banner = Offline mode is on: nothing is looked up, and results come only from what was saved on this computer.
demo-banner = Demo mode: these are fake example results for screenshots. Nothing is looked up and your data is not shown.
degraded-title = Some results could not be refreshed
outcome-offline = { $email }: offline mode, so the result saved on { $when } is shown.
outcome-offline-none = { $email }: offline mode, and no result has been saved yet.
outcome-limited = { $email }: XposedOrNot’s hourly limit is reached, so the result saved on { $when } is shown. After { $retry }, check again to refresh it.
outcome-limited-none = { $email }: XposedOrNot’s hourly limit is reached and no result has been saved yet. After { $retry }, check again to try again.
outcome-down = { $email }: XposedOrNot is not responding, so the result saved on { $when } is shown instead.
outcome-down-none = { $email }: XposedOrNot is not responding and no result has been saved yet. Try again later.
password-outcome-offline = The password was not checked: offline mode is on.
password-outcome-limited = The password could not be checked because of a rate limit. After { $retry }, check again to check it.
password-outcome-down = The password could not be checked: Pwned Passwords did not respond.
why-title = Why this score
why-factor-points = { $points } of { $cap } points
why-intro = Every point comes from a finding below. Each extra finding in a group counts a little less.

## Attribution (wherever results appear)

attribution-xon = Leak data: XposedOrNot (xposedornot.com)
attribution-pwned = Password check: Pwned Passwords (haveibeenpwned.com)
attribution-notice = Vestige is free for personal use, and its code is open source (Apache-2.0). Leak data comes from XposedOrNot, whose terms require a licence from XposedOrNot for any commercial use of their data. The leak data provider can be changed.

## Settings: offline and demo

settings-modes = Modes
settings-offline = Offline mode
settings-offline-help = No lookups at all. Checks use only results saved on this computer.
settings-username-check = Username check
settings-host-sites = Also check sites that show the username in their address
settings-host-sites-help = Off by default. Some websites give each member an address like username.example.com.
settings-host-sites-warning = { $count } sites of the list work this way. If you turn this on, others can see your username when Vestige checks those sites. This includes your DNS service (usually your internet provider) and anyone watching your network. That part of a web address is not encrypted. Vestige uses the DNS of your system and has no encrypted DNS of its own. A VPN with its own DNS gives the most privacy here.
settings-demo = Demo mode
settings-demo-help = Shows the fake “Typical” example instead of your results, for screenshots.
settings-attribution = Data sources

## Dashboard: username check

profiles-cancel = Cancel
profiles-about = Vestige looks for a public profile under each username on { $sites } websites from the WhatsMyName list. Only public profile pages are requested: no login, no password.
profiles-archived = The WhatsMyName project stopped on 2026-11-09, so some detections will slowly go out of date.
notice-title = Before the first username check
notice-body = For each username, Vestige will ask { $sites } websites for a public profile page. The requests go out from your own internet connection. Each site will see that your internet address asked for this username.
notice-body-2 = No password or login is used, and Vestige never tries to get around anti-bot checks such as CAPTCHAs. A check takes a few minutes and you can cancel it at any time.
notice-confirm = I understand that each site will see a request for my username.
notice-start = Start the check
notice-cancel = Not now
progress-title = Checking sites…
progress-count = { $done } of { $planned } site checks done
progress-outcomes = Found so far: { $found } · Uncertain: { $uncertain }
profiles-checked = Checked { $when } · { $sites } sites per username
profiles-stopped-cancelled = The check was cancelled before the end. Sites not checked count neither as found nor as clean.
profiles-stopped-offline = The check stopped because offline mode was turned on. Sites not checked count neither as found nor as clean.
profiles-none-found = No public profile was confirmed for your usernames.
profiles-possible-match = Possible match: check that this profile is really yours. Someone else may use the same username.
profiles-risk-title = Why it matters
profiles-risk-public = Public profiles let others link your accounts and learn more about you, which makes targeted scams more convincing.
profiles-risk-sensitive = This site is in a sensitive category: just having a profile there can reveal private information.
profiles-steps-title = What you can do
profiles-step-generic = Check the privacy settings of this account and limit what the profile shows to everyone. Look for the site’s official help page. Vestige has no checked guide for this site, so it shows no menu path.
profiles-step-generic-delete = If you no longer use the account, delete it: an unused account can still leak data. The site’s official help page explains how.
profiles-url = Profile address
profiles-sensitive-tag = Sensitive
profiles-uncertain-title = { $count ->
        [one] One site could not be checked reliably
       *[other] { $count } sites could not be checked reliably
    }
profiles-uncertain-help = These count neither as found nor as clean, and add no points. The site may block automated requests, ask to slow down, or have changed.
profiles-all = All
profile-group-social = Social
profile-group-professional = Professional
profile-group-hobbies = Gaming and hobbies
profile-group-sensitive = Sensitive
profile-group-other = Other
uncertain-blocked = The site refuses automated checks (it blocked the request or showed an anti-robot page). Vestige never tries to get around this.
uncertain-rate-limited = The site asked to slow down
uncertain-unreachable = No usable answer: the site took too long, could not be reached, or had a server error.
uncertain-unexpected = The site answered, but not the way the list expects. It has probably changed since the list was last updated (the list is archived).
uncertain-ambiguous = The answer matched both “found” and “not found”.
uncertain-redirected = The site sent Vestige to another page, often a sign-in or home page. Vestige does not follow it.
skipped-not-applicable = Not asked: this username cannot appear in this site’s address.
skipped-username-in-host = Not asked: this site puts the username at the start of its web address, which is off by default (Settings).
skipped-not-reached = Not asked: the check ended before this site.
once-help = No email and no profile needed. Each site on the list sees a request for this username. The result stays on this page only. It is not saved, not added to your history and does not change your score.
once-label = Username
once-button = Check this username
once-result-title = Result for this username
outcome-found = Found
outcome-not-found = Not found
outcome-error = Error
outcome-skipped = Skipped
sites-every = { $count ->
        [one] One site, site by site
       *[other] All { $count } sites, site by site
    }
sites-filter = Filter sites by result
profiles-host-sites-on = Username checks also include the sites that put the username in their address. Your internet provider and your network can see the username for those sites. You can turn this off in Settings.
profiles-list-technical = List: { $dataset }. Entries Vestige never uses: { $broken } marked broken, { $post } need a form submission, { $headers } need cookies or special headers, { $http } unencrypted, { $challenge } behind an anti-robot wall.
display-label = Detail level
display-simple = Simple
display-advanced = Advanced
settings-display-help = Simple uses plain language and shows the most useful things to do. Advanced adds technical details. This only changes what you see.
why-weights-version = Scoring weights version { $version }. The method is described in docs/scoring.md, in Vestige’s source code.
confidence-confirmed = confirmed
confidence-unverified = unverified
plan-step-key = Step key: { $key }
history-none = none
history-row-technical = Weights version { $version } · Leaks: { $breaches } · Sites: { $sites }
settings-export-schema = Format, in Vestige’s source code: docs/export-format.md; schema: docs/schema/vestige-export-v1.schema.json.
sites-http-status = HTTP { $code }
sites-approximate = Approximate, never proof. A profile found under this username may belong to someone else. A site may also have changed since the list was made.
attribution-wmn = Site list: WhatsMyName by Micah Hoffman and contributors (CC BY-SA 4.0), final version of 2026-11-09
error-no-usernames = Add at least one username first.
error-notice-required = Please confirm the notice first.
error-offline = Offline mode is on. Turn it off in Settings to run a check.
profiles-new-usernames = Some usernames were added after this check and have not been checked yet.

## Action plan (step 5)

plan-intro = Steps built from your latest results, most important first. Marking a step done does not change your score: only a new check can show that something changed.
plan-progress = { $done } of { $total } steps done
plan-no-steps = Your latest results have nothing to act on.
plan-demo = Demo mode: steps from the fake example. Done marks are not saved.
plan-mark-resolved = Mark as done
plan-mark-unresolved = Mark as not done
step-leaked-password-title = Change the leaked password everywhere you use it
step-leaked-password-body = A password you checked appears { $countText } times in leak lists. Attackers try such passwords on every site. Change it on every account where you use it, starting with your email, then banking and social accounts, and never use it again.
step-password-manager-title = Use a password manager
step-password-manager-body = A password manager creates and remembers a different strong password for every account, so one leak cannot open the others. Many are free, and your browser or phone may already include one.
step-two-factor-title = Turn on two-step verification
step-two-factor-body = With two-step verification, a leaked password alone is not enough to sign in. Turn it on first for your email account, then for banking and social accounts. An authenticator app is safer than text messages.
step-breach-title = Secure your { $service } account
step-breach-body-passwords = { $service } had a data leak ({ $date }) that included passwords. If you still have this account, change its password, and change it on every other site where you used the same one.
step-breach-body = { $service } had a data leak ({ $date }). If you still have this account, review it and change its password. Watch for scam emails that mention { $service }.
step-breach-unverified = The provider has not verified this leak.
step-breach-date-unknown = date unknown
step-breach-generic-title = What to do at { $service }
step-breach-generic-1 = Sign in and change the password to a new, unique one.
step-breach-generic-2 = Turn on two-step verification if the service offers it.
step-breach-generic-3 = Review recent sign-ins and connected devices or apps.
step-breach-generic-4 = If you no longer use the account, delete it.
step-breach-generic-note = Vestige has no guide for { $service } yet, so these are general steps. Look for them in the settings or help pages of the service.
step-profile-title = Review your { $site } profile
step-profile-body = A public profile on { $site } matches one of your usernames ({ $username }). If it is yours, check what it shows publicly, and delete it if you no longer use it. If it is not yours, there is nothing to do.
step-profile-body-sensitive = A public profile on { $site }, a sensitive site, matches one of your usernames ({ $username }). If it is yours, consider hiding or deleting it: its existence alone can reveal private information. If it is not yours, there is nothing to do.
step-profile-url = Profile address
card-guide-title = Steps at { $service }
card-unverified = Not verified
card-unverified-help = No official help page in this language confirms this step. Menu names may differ on your screen. Follow it with care.
card-menus-change = Menus change often. If a step does not match what you see, check the official help page below.
card-last-verified = Last checked { $date }
card-sources = Official help pages (copy the address into your browser)

## PDF export
pdf-title = Vestige report
pdf-date = Results as of { $date }
pdf-demo = Demo mode: fake example data, not your results.
pdf-warning = This file is sensitive. It lists where your data leaked and which accounts are exposed. Keep it in a safe place, do not send it by email or chat, and delete it when you no longer need it. Email addresses are masked.
pdf-warning-full = This file is sensitive. It lists where your data leaked and which accounts are exposed, with your full email addresses and profile addresses. Keep it in a safe place, do not send it by email or chat, and delete it when you no longer need it.
email-numbered = Email { $n } ({ $address })
pdf-emails = Email addresses checked
pdf-email-line = { $email }: found in { $countText } known leak(es)
pdf-email-unchecked = { $email }: could not be checked
pdf-profiles = Public profiles found
pdf-profiles-masked = Usernames are masked and profile addresses are left out.
pdf-footer = Made on this computer by Vestige. Nothing in this file was sent anywhere.

## History
history-intro = Each check adds one entry: the score, the level, the date, and the names of the leaks and sites found. No email address, username, profile address or password is kept in the history. Entries are deleted automatically after { $months } months.
history-demo = Demo mode: a fake history for screenshots. Nothing here is yours.
history-trend-title = Trend
history-trend-one = One result so far. The trend appears after the next check.
history-trend-label = Score over { $count } checks: from { $first } to { $last } out of 100.
history-changes-title = Since the previous check
history-changes-none = Same leaks, same profiles, same password result.
history-score-same = The score did not change.
history-score-up = The score went up by { $points ->
        [one] { $points } point
       *[other] { $points } points
    }.
history-score-down = The score went down by { $points ->
        [one] { $points } point
       *[other] { $points } points
    }.
history-new-breaches = New leaks: { $names }.
history-gone-breaches = No longer listed: { $names }.
history-new-profiles = New public profiles: { $names }.
history-gone-profiles = Profiles no longer found: { $names }.
history-password-now = The password you checked is now in leak lists.
history-password-gone = The password you checked is no longer found in leak lists.
history-weights-changed = The scoring rules changed between these two checks, so part of the difference comes from the rules.
history-list-title = Past results
history-row-counts = { $breaches ->
        [one] { $breaches } leak
       *[other] { $breaches } leaks
    }, { $profiles ->
        [one] { $profiles } public profile
       *[other] { $profiles } public profiles
    }
history-delete = Delete
history-delete-entry = Delete the entry of { $date }
history-clear = Delete the whole history
history-clear-confirm = Delete every entry? Your latest result stays.
history-clear-yes = Yes, delete
history-cancel = Cancel

## Settings: export and data
settings-export = PDF report
settings-export-body = Saves your latest results as a PDF file in your Downloads folder. The file is made on this computer; nothing is sent anywhere.
settings-export-warning = The file is sensitive: it lists where your data leaked and which accounts are exposed. It is not encrypted. Keep it in a safe place. Do not send it by email or chat. Delete it when you no longer need it.
settings-export-full = Include my full email addresses and the addresses of my profiles (masked and left out by default)
settings-export-button = Export as PDF
settings-export-saved = Saved in your Downloads folder as
settings-data-profile = Your email addresses, usernames and phone numbers, until you remove them. Removing one also removes its results.
settings-data-latest = Your latest results in full, until the next check replaces them.
settings-data-history = One history entry per check (score, date, names of leaks and sites), for 24 months.
settings-data-lookups = Saved leak lookups, used when the service cannot be reached, for 30 days.
settings-data-password = A password you check is never saved.
settings-data-traffic = Traffic: a summary per day and the names of programs, only if you turned them on.
settings-delete-all-note = The window’s own cache (WebView2) is deleted every time Vestige closes, and again before it starts. Vestige then starts again as on first use, with a new, empty database. PDF files you exported are yours to delete.
settings-delete-all-note-linux = Vestige then starts again as on first use, with a new, empty database. PDF files you exported are yours to delete.
settings-delete-all-confirm = I understand that this deletes everything Vestige stored and cannot be undone.
error-no-results = There are no results yet. Run a check first.
error-export = The PDF file could not be saved to your Downloads folder.

## Network ledger

ledger-intro-title = What Vestige sent over the network
ledger-intro = Every request Vestige itself sent since you opened it: which host, when, why, what kind of data it carried, and how big it was. Vestige only contacts a service when you start a check.
ledger-session-only = Kept in memory for this session only: closing Vestige erases it. No address, username, password or web address is recorded here, only host names, times, purposes and sizes.
ledger-webview-note = This list shows only the requests Vestige makes. The window is drawn by Microsoft Edge WebView2, a part of Windows. What WebView2 sends on its own is outside Vestige’s reach and is not listed here. Vestige gives WebView2 nothing to send.
ledger-webview-note-linux = This list shows only the requests Vestige makes. The window is drawn by WebKitGTK, a part of your Linux system. What it sends on its own is outside Vestige’s reach and is not listed here. Vestige gives it nothing to send.
ledger-requests-title = Requests this session
ledger-empty = No request has left this computer since you opened Vestige.
ledger-refresh = Refresh
ledger-clear = Clear the list
ledger-col-host = Host
ledger-col-purpose = Why
ledger-col-data = Data sent
ledger-col-requests = Requests
ledger-col-sent = Sent
ledger-col-received = Received
ledger-col-last = Last request
ledger-purpose-breach = Leak lookup
ledger-purpose-password = Password check
ledger-purpose-username = Username check
ledger-data-email = one email address
ledger-data-prefix = 5 characters of the password’s fingerprint (never the password)
ledger-data-username = one username
ledger-requests-count = { $count ->
    [one] { $count } request
   *[other] { $count } requests
}
ledger-total-line = { $requests }, each carrying { $data }. Sent: { $sent }. Received: { $received }.
ledger-unanswered = { $count } without an answer
ledger-show-all = Show all { $count } hosts
ledger-dropped = The list is full: the { $count } oldest requests are no longer shown.
ledger-sizes-note = “Sent” is the approximate size of each request (address and headers) before encryption; “Received” is the size of the answers. A retry counts as a request.
size-b = { $n } B
size-kb = { $n } kB
size-mb = { $n } MB
size-gb = { $n } GB
ledger-allowed-title = Hosts Vestige is able to contact
ledger-allowed-intro = Vestige refuses to send a request to any host that is not on this list, before anything leaves the computer.
ledger-allowed-lookups = Leak checks (email addresses and passwords)
ledger-allowed-line = { $purpose }: receives { $data }, and your IP address.
ledger-allowed-usernames = Username checks
ledger-allowed-usernames-intro = { $count } hosts from the WhatsMyName list (some sites share a host). Each one receives a request for your username’s public page, and your IP address.
ledger-allowed-show-sites = Show the { $count } hosts
ledger-allowed-host-sites = Sites that show the username in their address
ledger-host-sites-off = Off (the default): Vestige cannot contact these { $count } sites. Their addresses look like username.example.com, so your DNS resolver and your network would see the username. You can turn them on in Settings.
ledger-host-sites-on = On: username checks also contact these { $count } sites. Their addresses contain your username, so your DNS resolver and your network see it. You can turn them off in Settings.
ledger-allowed-nothing-else = Nothing else: no update check, no telemetry, no crash report, no font or script from the Internet.

## Password generator

generator-output-title = Generated password
generator-announce-new = New password generated.
generator-timed-out = The password was cleared from this page after { $minutes } minutes. Make a new one when you need it.
generator-legend-letters = Letters
generator-legend-digits = Digits (underlined)
generator-legend-symbols = Symbols (bold)
generator-bits-short = { $bits } bits
generator-strength-basic = Basic
generator-strength-basic-help = Could be guessed with a lot of computing power if a site’s password list leaks. Adding characters helps most.
generator-strength-good = Good
generator-strength-good-help = Out of reach of guessing online, and costly to guess even from a leaked password list.
generator-strength-strong = Strong
generator-strength-strong-help = Beyond what guessing can realistically reach today.
generator-strength-very-strong = Very strong
generator-strength-very-strong-help = As hard to guess as a modern encryption key.
generator-bits-explained = { $length } characters, each picked at random from { $chars }: { $bits } bits. Each extra bit doubles the number of guesses needed. This holds only if you use the password on one site.
generator-new = New password
generator-copy = Copy
generator-copied = Copied. The clipboard will be cleared in { $secs } seconds if it still holds this password.
generator-clipboard-cleared = Time is up: Vestige cleared the clipboard, unless you copied something else since.
generator-copy-failed = The password could not be copied. Another program may be using the clipboard; try again.
generator-error = The password could not be made. Try again.
generator-options-title = Options
generator-length = Length
generator-length-help = From { $min } to { $max } characters.
generator-length-number = Length in characters
generator-short-hint = Fewer than { $n } characters. Use { $n } or more when the site allows it.
generator-lower-always = Lower-case letters (a–z) are always used.
generator-upper = Capital letters (A–Z)
generator-upper-help = Adds 26 characters to choose from.
generator-digits = Digits (0–9)
generator-digits-help = Adds 10 characters to choose from.
generator-symbols = Symbols (!#$%&*…)
generator-symbols-help = Adds 16 common symbols (no quotes, spaces or slashes).
generator-look-alikes = Avoid look-alike characters
generator-look-alikes-help = Leaves out O, 0, l, 1 and I, which are easy to mix up when typing by hand.
generator-one-of-each = At least one of each kind
generator-one-of-each-help = Every kind turned on appears at least once. The strength shown takes this into account.
generator-privacy-title = What happens to this password
generator-privacy-random = It is made on this computer with the operating system’s secure random generator. Nothing is sent over the network.
generator-privacy-nothing-saved = It is never saved, logged, or added to the history or the PDF. It disappears from this page when you leave it, make a new one, or after { $minutes } minutes. Only your options are remembered. The window’s memory cannot be wiped with certainty, so close Vestige when you are done.
generator-privacy-clipboard = Copy keeps the password out of the Windows clipboard history (Win+V) and the cloud clipboard. The clipboard is cleared after { $secs } seconds. Other clipboard tools may still keep a copy; Vestige cannot control them.
generator-privacy-clipboard-linux = Copy marks the password as secret. Clipboard history tools that respect this mark, such as KDE’s Klipper, leave it out. After { $secs } seconds, the clipboard is cleared if it still holds this password. Other clipboard tools may still keep a copy; Vestige cannot control them.
generator-privacy-manager = Vestige has no vault. Store the password in a password manager.
error-clipboard = The clipboard could not be used. Try again.

## My connections

conn-intro = Which programs on this computer are connected to other computers right now. Vestige takes this snapshot only when you ask. Nothing is recorded, saved or looked up online.
conn-refresh = Refresh
conn-taken-at = Snapshot taken { $time }
conn-normal-title = Is this normal?
conn-normal-why = Why?
conn-normal-counts = Known: { $known } · Not on Vestige’s list yet: { $notOnList } · To look at: { $toCheck }.
conn-normal-not-on-list-help = Not being on Vestige’s list is normal: the list is short and growing, and most programs are fine. It says nothing bad about a program.
conn-normal-to-check = { $count ->
        [one] One program shows something unusual.
       *[other] { $countText } programs show something unusual.
    } It may be a known name in an odd folder, or a name that copies a system program. It may also run from a temporary or Downloads folder. Take a look below. That alone does not mean anything is wrong.
conn-normal-open-help = Many programs do this for normal reasons. Examples: sharing files or a printer, casting to a TV, games, or syncing your own devices.
conn-tag-not-on-list = Not on Vestige’s list yet
conn-name-undocumented = The maker does not document this program name.
conn-note-not-on-list = This program is not on Vestige’s list yet. That is normal for most programs: the list is short. If you do not recognise it, look up its name and publisher.
conn-note-name-match-only = Known by its name only. The list does not say where this program is installed, so its folder is not checked.
conn-note-imitates-system = Its name looks like a part of the operating system but is slightly different. That can be harmless, but programs sometimes borrow familiar names: check where it is installed and who made it.
conn-note-temporary-folder = It runs from a temporary or Downloads folder, where programs are not normally installed. Installers often do this; if you are not installing something, check what it is.
conn-normal-none = No program is connected to the internet right now.
conn-normal-online = { $count ->
        [one] One program is
       *[other] { $countText } programs are
    } connected to the internet, to { $serverCount ->
        [one] one address
       *[other] { $servers } addresses
    }.
conn-normal-open = { $count ->
        [one] One program accepts
       *[other] { $countText } programs accept
    } connections from other devices on your network.
conn-normal-unidentified-windows = Windows did not say which program owns { $count ->
        [one] one connection.
       *[other] { $countText } connections.
    } That needs administrator rights. Vestige does not ask for them.
conn-normal-unidentified-linux = Linux did not say which program owns { $count ->
        [one] one connection.
       *[other] { $countText } connections.
    } Programs of other users and system services need root rights. Vestige does not ask for them.
conn-limits = Vestige compares program names with a short reviewed list. A familiar name is not proof: Vestige only shows what the operating system reports, never what is sent. It never closes or blocks a program.
conn-programs-title = Programs connected now
conn-empty = No program is connected to another computer right now.
conn-error = The connection list could not be read.
conn-demo = Example data (demo mode): these are not this computer’s connections.
wifi-demo = Example data (demo mode): this is not this computer’s Wi-Fi.
firewall-demo = Example data (demo mode): these are not this computer’s firewall rules.
conn-recently-closed = { $count ->
        [one] One connection that just closed is
       *[other] { $count } connections that just closed are
    } not shown.
conn-tag-take-a-look = Take a look
conn-tag-unidentified = Unidentified
conn-tag-system-windows = Part of Windows
conn-tag-system-linux = Part of Linux
conn-tag-known = Known program
conn-unidentified-name = Unknown program
conn-note-unusual-folder = The name is on Vestige’s list, but this copy runs from another folder than usual. That can be harmless (a portable copy) or a program borrowing a familiar name.
conn-note-name-only = Its folder could not be read without administrator or root rights, so only the name was checked.
conn-row-internet = { $count ->
        [one] 1 connection
       *[other] { $count } connections
    } to the internet
conn-row-local = { $count ->
        [one] 1 connection
       *[other] { $count } connections
    } on the local network
conn-row-listening = Accepts connections from other devices
conn-row-listening-local = Listens on this computer only
conn-publisher = Publisher: { $publisher }
conn-source = Source of this entry: { $source }
conn-details-addresses = Addresses
conn-details-listening = Listening ports
conn-details-pids = Process numbers
conn-details-folder = Folder
conn-details-folder-unknown = Not readable without administrator or root rights.
conn-reach-internet = internet
conn-reach-local = local network
conn-what-title = What you can do
conn-what-body = If you do not recognise a program: note its name and folder, find the publisher’s official site, and uninstall what you do not use. To stop a program from connecting, use its own settings or your firewall.
error-connections = The connection list could not be read.
conn-listen-open = open to other devices
conn-note-windows-system = This is the “System” program of Windows. It runs the core of Windows and its drivers. Vestige has no Microsoft page to cite for it, so it is not marked as known. It is often file and printer sharing. If you do not share files on this network, you can turn sharing off in Windows Settings.

## My connections, review 2: where it goes, Wi-Fi

attribution-dbip = Countries and network owners: IP Geolocation by DB-IP (db-ip.com), CC BY 4.0, edition 2026-11; part of DB-IP’s data comes from GeoNames (geonames.org), CC BY 3.0
conn-attribution = IP Geolocation by DB-IP (db-ip.com), CC BY 4.0, edition 2026-11. Part of DB-IP’s data comes from GeoNames (geonames.org), CC BY 3.0. Looked up on this computer: no address leaves it.
conn-approximate = Approximate, never proof: the country is where an address is located or registered, not who owns or controls the server. Content networks, cloud providers and VPNs often make it misleading.
conn-where-title = Where does it go?
conn-where-countries = By country
conn-where-networks = By network operator
conn-where-unknown = Not in the database
conn-where-row = { $connections ->
        [one] 1 connection
       *[other] { $connections } connections
    } to { $addresses ->
        [one] 1 address
       *[other] { $addresses } addresses
    }
conn-where-none = No connection to the internet right now, so nothing to place.
conn-where-placed = { $placed } of { $count ->
        [one] 1 internet address was
       *[other] { $countText } internet addresses were
    } placed in a country.
conn-where-top = Countries with the most connections: { $countries }.
conn-where-more = { $count ->
        [one] one more country
       *[other] { $countText } more countries
    }
conn-where-network = Network operator with the most connections: { $owner }
conn-where-country-count = { $country } ({ $count })
conn-place-unknown = Country unknown
conn-asn = AS{ $asn }
wifi-title = My Wi-Fi
wifi-not-wifi = This computer’s internet connection does not go through Wi-Fi right now.
wifi-unavailable = The system did not report the Wi-Fi state.
wifi-internet-elsewhere = Wi-Fi is connected. Windows reports another connection, such as a VPN or a cable, as the one that carries your internet traffic.
wifi-protection = Protection
wifi-encryption = Encryption
wifi-signal = Signal
wifi-bars = { $bars } of 5 bars
wifi-not-reported = Not reported
wifi-protection-linux = Not available on Linux yet: it would need access to NetworkManager, which Vestige does not have.
wifi-no-name = Vestige does not read the name of the network, the address of the router, the channel or your location.
wifi-protection-open = No password
wifi-protection-open-help = People nearby can see traffic that is not encrypted some other way. Websites using HTTPS stay encrypted.
wifi-protection-enhanced-open = Enhanced Open (no password, encrypted)
wifi-protection-enhanced-open-help = No password is needed, but each device’s traffic is encrypted.
wifi-protection-wep = WEP (outdated)
wifi-protection-wep-help = WEP can be broken quickly with free tools. If your router offers WPA2 or WPA3, switch to it.
wifi-protection-wpa = WPA (outdated)
wifi-protection-wpa-help = WPA is outdated. If your router offers WPA2 or WPA3, switch to it.
wifi-protection-wpa2-personal = WPA2-Personal
wifi-protection-wpa2-personal-help = Widely used and sound with a long, unique Wi-Fi password.
wifi-protection-wpa2-enterprise = WPA2-Enterprise
wifi-protection-wpa2-enterprise-help = Each person signs in with their own account, as at work or school.
wifi-protection-wpa3-personal = WPA3-Personal
wifi-protection-wpa3-personal-help = The current standard for home networks.
wifi-protection-wpa3-enterprise = WPA3-Enterprise
wifi-protection-wpa3-enterprise-help = The current standard for work and school networks.
wifi-protection-other = Other
wifi-protection-other-help = The system reported a type Vestige does not describe.
wifi-encryption-none = None
wifi-encryption-wep = WEP (outdated)
wifi-encryption-tkip = TKIP (outdated)
wifi-encryption-ccmp = AES (CCMP)
wifi-encryption-gcmp = AES (GCMP)
wifi-encryption-other = Other
error-open-link = The page could not be opened in your web browser.

## Best practices

bp-intro = After Vestige shows what is exposed, these trusted tools, habits and official sources can help you reduce it. Vestige never runs, installs or downloads anything from this page.
bp-how-title = How we choose
bp-how-1 = A real open-source licence whenever possible, shown on each entry.
bp-how-2 = Public security audits or certifications are listed; when there are none, we say so.
bp-how-3 = Maintained: we show who maintains it and its latest release or change, with the date.
bp-how-4 = No ads, no affiliate links, no sponsors. We do not rank entries.
bp-how-5 = Official sources from several regions for your rights and for cyber safety, each labelled with its region.
bp-how-6 = Every entry lists the pages we read and the day we checked them. Things change: check again before relying on an entry.
bp-how-7 = A good reputation and no known security problem. Tools that change your device are listed only when well known and maintained.
bp-cat-accounts = Passwords and accounts
bp-cat-browser = Browsers
bp-cat-network = Network and DNS
bp-cat-messaging-email = Messaging and email
bp-cat-devices = Devices
bp-cat-phone-family = Android, phones and family
bp-cat-checking-tools = Checking tools
bp-cat-cloud-files = Cloud and files
bp-cat-office-creative = Office and creative
bp-cat-music-media = Music and media
bp-cat-tv = TV
bp-cat-rights = Your privacy rights
bp-platform-windows = Windows
bp-platform-macos = macOS
bp-platform-linux = Linux
bp-platform-android = Android
bp-platform-ios = iOS
bp-platform-tv = TV
bp-platform-web = Web browser
bp-platforms = Works on
bp-replaces = Replaces: { $names }
bp-last-activity = Latest activity
bp-region = Region: { $region }
bp-draft = Draft: waiting for review
bp-changes-device = This changes your device; make a backup first.
bp-filter-topic = Topic
bp-filter-platform = Platform
bp-filter-platform-all = All platforms
bp-rights-title = Rights many privacy laws give you
bp-rights-1 = See the information an organization holds about you.
bp-rights-2 = Have wrong information corrected.
bp-rights-3 = Have your information deleted, in many cases.
bp-rights-4 = Say no to its sale, its sharing or its use for ads.
bp-rights-5 = Ask the organization first. If it does not answer, contact the regulator where you live.
bp-rights-6 = Your rights depend on where you live. This is general information, not legal advice.
bp-cat-learning = Learning
bp-cat-debloat = Debloat and OS privacy
bp-debloat-title = Before you change your system
bp-debloat-1 = Back up your files first.
bp-debloat-2 = Create a restore point (Windows) or a snapshot (Linux) so you can go back.
bp-debloat-3 = Read any script before running it, and never run a script you have not reviewed.
bp-debloat-4 = These tools change system settings. Some changes can break updates or apps. This page does not tell you to remove any particular app.
bp-licence = Licence
bp-open-source = Open source
bp-open-source-yes = Yes
bp-open-source-partly = Partly
bp-open-source-no = No
bp-open-source-not-applicable = Not applicable
bp-maintenance = Maintenance
bp-audit = Audits
bp-checked = Checked on { $date }
bp-sources = Pages we read
bp-open = Open the page
bp-open-named = Open the page: { $name }
bp-leave = This opens { $host } in your web browser and leaves Vestige. Vestige itself makes no connection.
bp-continue = Open in my browser
bp-cancel = Cancel
bp-opened = Sent to your web browser.
settings-export-json-button = Export as JSON
settings-export-json-note = The JSON file follows a documented format (vestige-export, version 1) so other tools can read it. It always masks email addresses and usernames, never contains a password, and adds profile addresses only when the box above is ticked.
trust-help = Every request Vestige itself sends is listed in Requests sent. Click to open it.
## Command-line tool (vestige)
cli-version = vestige { $version }
cli-hint-help = Run `vestige help` to see the commands.
cli-error-no-command = No command given.
cli-error-unknown-command = Unknown command.
cli-error-unknown-option = Unknown option.
cli-error-missing-value = The option { $flag } needs a value.
cli-error-bad-value = The value of { $flag } is not valid.
cli-error-not-for-command = The option { $flag } does not apply to `{ $command }`.
cli-error-missing-number = Give the number shown by `vestige profile` (1, 2, …).
cli-error-unexpected-argument = Unexpected argument. Values such as addresses and usernames are read from standard input, never from the command line.
cli-error-no-such-number = There is no entry with that number. Run `vestige profile` to see the numbers.
cli-consent-required = First, confirm that you will check only your own data: run `vestige consent` (or accept in the app).
cli-notice-required = Each site will see a request for your username. To go ahead, run the command again with --accept-notice.
cli-no-emails = Your profile has no email address. Add one with `vestige profile add-email` (the address is read from standard input).
cli-no-usernames = Your profile has no username. Add one with `vestige profile add-username` (read from standard input).
cli-offline = Offline mode is on: no lookup was sent. Saved results only, where there are any.
cli-no-results = Nothing has been checked yet. Run `vestige check`.
cli-storage-in-use = Vestige’s data is in use by the app. Close the Vestige window, then try again.
cli-stdin-empty = Nothing was read from standard input.
cli-full-warning = Full details are shown: your full email addresses, usernames and profile addresses. Keep this output private.
cli-masked-note = Email addresses and usernames are masked. Use --full to show them.
cli-incomplete = Some lookups could not run, so this result is incomplete. It never counts as clean.
cli-username-numbered = Username { $n } ({ $username })
cli-added = Added: { $item }
cli-removed = Removed: { $item }
cli-profile-empty = Your profile is empty.
cli-status-profile = Profile: { $emails } email address(es), { $usernames } username(s).
cli-status-consent-yes = Agreement to check only your own data: given.
cli-status-consent-no = Agreement to check only your own data: not given yet (run `vestige consent`).
cli-status-offline-on = Offline mode: on.
cli-status-offline-off = Offline mode: off.
cli-status-last-check = Last check: { $date }, score { $score } / 100 ({ $level }).
cli-status-never = Last check: none yet.
cli-consent-prompt = Type “yes” to confirm that this is your own data:
cli-consent-done = Thank you. You can now run `vestige check`.
cli-consent-declined = Not confirmed. Nothing was saved.
cli-written = Written to { $file }.
cli-file-exists = That file already exists. Use --force to replace it.
cli-file-failed = The file could not be written.
cli-plan-empty = No action needed for now.
cli-plan-resolved = resolved
cli-requests-none = Requests sent: none.
cli-requests-title = Requests sent: { $count }.
cli-requests-purpose = { $purpose }: { $count } requests to { $hosts } hosts.
cli-check-running = Checking { $count } email address(es)…
cli-check-usernames-running = Checking { $count } username(s) on { $sites } websites. This takes a few minutes…
cli-conn-row = { $name }: { $tag }. Internet: { $internet }, local network: { $local }.
cli-help-intro = Vestige checks your own online exposure and tells you what to do about it. Same data and rules as the app.
cli-help-usage = Usage:
cli-help-commands = Commands:
cli-help-status = Profile counts, last check and score
cli-help-profile = Your email addresses and usernames (masked)
cli-help-profile-add-email = Add an email address (read from standard input)
cli-help-profile-add-username = Add a username (read from standard input)
cli-help-profile-remove-email = Remove email address number n
cli-help-profile-remove-username = Remove username number n
cli-help-consent = Confirm that you will check only your own data
cli-help-check = Check your exposure now (sends lookups) and show the report
cli-help-report = Show the latest report (nothing is sent)
cli-help-plan = Show your action plan (nothing is sent)
cli-help-connections = Which programs on this computer are connected (live, never saved)
cli-help-generate = Make a random password (shown once, never saved)
cli-help-help = Show this help
cli-help-version = Show the version
cli-help-options = Options:
cli-help-opt-lang = Language of the output (default: the app’s choice, else English)
cli-help-opt-quiet = No progress or request summary on standard error
cli-help-opt-full = Show full addresses and usernames (with a warning)
cli-help-opt-json = JSON output (report: the app’s export format)
cli-help-opt-output = Write to a file; an existing file is replaced only with --force
cli-help-opt-fail-on = Exit with code 3 if the score is at or above this level
cli-help-opt-offline = No lookup: saved results only
cli-help-opt-password-stdin = Also check a password, read from standard input
cli-help-opt-usernames = Also check your usernames on public websites
cli-help-opt-length = Password length (default 20)
cli-help-opt-kinds = Leave out capital letters, digits or symbols
cli-help-opt-look-alikes = Leave out O, 0, l, 1 and I
cli-help-exit = Exit codes:
cli-help-exit-0 = Done
cli-help-exit-1 = Unexpected error
cli-help-exit-2 = Invalid command line or value
cli-help-exit-3 = Score at or above --fail-on
cli-help-exit-4 = Incomplete: some lookups could not run, or nothing checked yet
cli-help-exit-5 = Data unavailable (app open, key missing) or agreement needed
cli-help-privacy = Only your own profile is used (at most 10 addresses and 10 usernames). Output is masked unless you add --full. Lookups go only to the services listed in Vestige’s Requests sent page.

## Simple mode v2 (docs/design/simple-mode-v2.md): first run, Home, Why?, My plan
how-it-works-title = How Vestige works
firstrun-welcome-title = Welcome to Vestige
firstrun-welcome-body = Vestige shows what your email addresses, usernames and phone numbers reveal, and what to do about it. Your results stay on this computer.
firstrun-agree = This is my own information. I will not check other people.
firstrun-password-label = Password to check
simple-check = Check
simple-result-low = Good news: little of your information is out there.
simple-result-medium = Some of your information has leaked. A few steps will help.
simple-result-high = Your information has leaked in several places. Let us fix the most important first.
simple-result-none = Your address was not found in known leaks.
simple-result-incomplete = We could not check everything. Try again later. This is not a clean result.
simple-status-unknown = Not checked
simple-why = Why?
simple-why-score = Your score: { $score } out of 100
simple-password-leaked = The password you checked was in a leak. Change it everywhere you use it.
simple-password-fine = The password you checked was not found in known leaks.
simple-next-step = Your next step
simple-show-me = Show me how
simple-all-done = You did every step. Check again in a few months.
simple-past-checks = See past checks
simple-nav-home = Home
simple-nav-plan = My plan
simple-plan-progress = { $done } of { $total } done
simple-done = It’s done
simple-not-done = Not done yet
simple-help-link = Official help page
simple-go-home = Go to Home to check

## Simple mode v2, batch B: the other pages, Advanced filters, Bigger text
simple-nav-history = Past checks
simple-nav-computer = My computer
simple-nav-generator = Password maker
simple-nav-learn = Learn
simple-nav-ledger = Requests sent
simple-trust-requests = { $count ->
    [0] Vestige has sent nothing yet.
    [one] Vestige has sent 1 request since you opened it.
   *[other] Vestige has sent { $count } requests since you opened it.
}
simple-requests-count = { $count ->
    [one] 1 request
   *[other] { $count } requests
}
simple-trend-better = Better than last time.
simple-trend-worse = Worse than last time. Your plan shows what to do.
simple-trend-same = Same as last time.
simple-back-home = Back to Home
simple-where-top = Most connections go to: { $countries }.
simple-where-none = No connection to the internet right now.
simple-wifi-fine = Your Wi-Fi is protected with a password.
simple-wifi-open = Your Wi-Fi has no password. People nearby could see what you send.
simple-other-programs = { $count ->
    [one] Other programs (1)
   *[other] Other programs ({ $count })
}
simple-length-short = Short
simple-length-normal = Normal
simple-length-long = Long
simple-another = Make another
simple-topic-count = { $count ->
    [one] 1 tip
   *[other] { $count } tips
}
simple-all-topics = All topics
simple-username-found = { $count ->
    [0] Not found on any site.
    [one] Found on 1 site. Is this you?
   *[other] Found on { $count } sites. Is this you?
}
simple-username-not-checked = { $count ->
    [one] Not checked on 1 site. This is not a clean result.
   *[other] Not checked on { $count } sites. This is not a clean result.
}
simple-save-report = Save my report (PDF)
settings-bigger-text = Bigger text
settings-bigger-text-help = Makes all text larger in both views.
filter-all = All
filter-no-match = Nothing matches these filters.
history-filter = Filter by level
plan-filter = Show steps
plan-filter-to-do = To do
plan-filter-done = Done
conn-search = Search a program
conn-filter-tag = Filter by kind
conn-filter-reach = Filter by where it goes
conn-filter-system = System
conn-filter-internet = Internet
conn-filter-local = Local network
ledger-search = Search a host
ledger-filter-purpose = Filter by purpose
bp-search = Search
bp-filter-open-source = Open source only
sites-search = Search a site
simple-computer-fine = Everything looks normal.
simple-computer-look = { $count ->
    [one] 1 program is worth a look. This does not mean it is bad.
   *[other] { $count } programs are worth a look. This does not mean they are bad.
}

## My computer reads nothing until asked (owner, 2026-11-21)
conn-ask-title = What this page looks at
conn-ask-body = Vestige can show which programs on this computer are connected. It can also show how your Wi-Fi is protected and which countries the connections go to. It looks only when you ask. It all stays on this computer: nothing is saved or sent.
conn-ask-button = Look at my computer
conn-remember = Remember my choice
conn-remember-help = Vestige will then look each time you open this page. You can turn this off in Settings.
conn-auto-refresh = Look again every 30 seconds while this page is open
settings-computer-remember = Look when the page opens
settings-computer-remember-help = Set by “Remember my choice”. Off: the page waits for your click.

## UI v3 batch 1: page purposes and the sidebar's Records group (docs/design/ui-v3.md)
page-purpose-home = Your result and what to do next.
page-purpose-plan = The steps that lower your risk, most important first.
page-purpose-history = Your earlier results, to see if things get better.
page-purpose-computer = See which programs on this computer use the internet. Nothing is read until you ask.
page-purpose-generator = Make a strong password, or check one you use.
page-purpose-learn = Tools, habits and official sources that help you stay safe.
page-purpose-ledger = Everything Vestige sent over the internet since you opened it.
page-purpose-settings = Choose how Vestige looks and what it keeps.
nav-group-records = Records

## Home, redone (docs/design/ui-v3.md, section 12)
home-info-title = Your information
home-info-intro = Vestige checks these for you. They stay on this computer.
home-info-empty = Nothing added yet.
home-type = What to add
home-type-email = Email
home-type-username = Username
home-type-phone = Phone
home-item-email = Email { $n }
home-removed = Removed.
home-undo = Undo
home-undo-label = Undo: put back { $item }
home-add-email = Add an email address
home-add-username = Add a username
home-add-phone = Add a phone number
home-phone-placeholder = 514 555 0123
home-why-empty = Add an email address, a username or a phone number first.
home-why-running = A check is running.
home-why-offline = Usernames cannot be checked in offline mode.
home-what-sent = Emails go to one leak service (XposedOrNot). Usernames go to each site on the list, after a notice.
home-empty-title = Nothing checked yet
home-empty-body = Add an email address, a username or a phone number in Your information below. Then press Check.
home-empty-ready = Your list is ready. Press Check when you want.
home-once-link = Check a name once, without saving it
generator-check-title = Is my password safe?
generator-check-button = Check this password
generator-check-demo = Demo mode: nothing was checked.
generator-check-empty = Type a password first.
generator-check-add-plan = Add to my plan
generator-check-added = Added to your plan. The password itself is not saved.
gauge-caption = Risk score
gauge-low = 0 · low
gauge-high = 100 · high
summary-show-full = Show the full summary
summary-show-short = Show less
page-sections = Page sections
conn-tab-connections = Connections
conn-tab-wifi = Wi-Fi
conn-ask-connections = Look at my connections
conn-ask-wifi = Look at my Wi-Fi
generator-tab-make = Make a password
settings-tab-general = General
settings-tab-privacy = Privacy and data
settings-tab-reports = Reports
settings-tab-about = About
history-axis = Risk score (higher means more risk)
## Phone numbers (docs/design/phone-lookup.md)
home-item-phone = Phone { $n }
home-phone-hint = For other countries, start with + and the country code.
home-phone-sent = Phone numbers are read on this computer. Nothing is sent.
error-invalid-phone = This is not a phone number Vestige can read.
phone-yes = Yes
phone-no = No
phone-valid = Valid number
phone-possible = Possible length for this country
phone-format-international = International
phone-format-national = National
phone-format-e164 = E.164
phone-show-full = Show the full number
phone-hide-full = Hide the full number
phone-country = Country
phone-read-as-plus-one = Read as a North American number (+1), because it has no + at the start. For another country, add + and the country code.
phone-area = Area
phone-area-note = Where the number was given out, not where you live.
phone-area-data-name = Place names are written as in the data.
phone-type = Line type
phone-type-fixed = Landline
phone-type-mobile = Mobile
phone-type-fixed-or-mobile = Landline or mobile
phone-type-toll-free = Toll-free
phone-type-premium = Premium rate
phone-type-shared-cost = Shared cost
phone-type-voip = Internet phone
phone-type-personal = Personal number
phone-type-pager = Pager
phone-type-uan = One number for a company
phone-type-voicemail = Voicemail
phone-type-unknown = Unknown
phone-type-fixed-or-mobile-note = The data cannot tell them apart for this country.
phone-carrier = Original carrier
phone-carrier-note = The number may have moved to another one.
phone-not-in-data = Not in the data for this country
phone-time-zones = Time zones
phone-time-zones-many = { $count } time zones, for the whole country code
phone-data-date = Phone data: libphonenumber { $version } ({ $date })
phone-learn-title = What someone can learn from this number
phone-learn-place = { $type ->
    [mobile] This is a mobile number from { $place }.
    [fixed] This is a landline number from { $place }.
    [fixed-or-mobile] This is a landline or mobile number from { $place }.
    [toll-free] This is a toll-free number from { $place }.
    [premium] This is a premium rate number from { $place }.
    [shared-cost] This is a shared cost number from { $place }.
    [voip] This is an internet phone number from { $place }.
    [personal] This is a personal number from { $place }.
    [pager] This is a pager number from { $place }.
    [uan] This is a company number from { $place }.
    [voicemail] This is a voicemail number from { $place }.
   *[unknown] This is a number from { $place }.
}
phone-learn-no-name = The number itself does not show your name or address.
phone-learn-lists = But many sites and lists link numbers to names. Anyone who has it can call or text you.
phone-learn-codes = A mobile number also gets sign-in codes. Protect it at your carrier.
phone-learn-not-valid = This number is not in use in Vestige’s data. It shows nothing more.
phone-show-more = Show more
phone-show-less = Show less
phone-no-score = Phone numbers do not change the score. There is no leak data for them.
phone-add-plan = Add to my plan
phone-added = Added to your plan.
phone-once-link = Check a number once, without saving it
phone-once-help = The number stays on this page only. It is not saved, not added to your history and does not change your score. Nothing is sent.
phone-once-label = Phone number
phone-once-button = Check this number
phone-source = Official page (Government of Canada): { $url }
step-phone-pin-title = Protect your phone number at your carrier
step-phone-pin-body = Ask your carrier to add a PIN or a passcode to your account, and to lock your number against transfers. Then nobody can move your number to another SIM card or carrier without it.
step-phone-app-codes-title = Get sign-in codes from an app, not by text message
step-phone-app-codes-body = Where a site allows it, use an authenticator app or a security key. Text message codes can be stolen if someone takes over your number.
step-phone-dncl-title = Register on the National Do Not Call List
step-phone-dncl-body = It is free, and it reduces calls from telemarketers. Register only on the official site, or by phone from the number itself.
pdf-phones = Phone numbers
pdf-phones-masked = Numbers are masked. Area, original carrier and time zones are left out.
pdf-phone-carrier = original carrier { $carrier }
cli-help-profile-add-phone = Add a phone number (read from standard input; without +, read as +1)
cli-help-profile-remove-phone = Remove phone number n
## Clean a file (docs/design/metadata.md)
simple-nav-clean = Clean a file
page-purpose-clean = See what a file hides, then remove it. All on this computer.
clean-demo = Demo: three sample files made by Vestige, with fake details. Nothing is written.
clean-drop = Drop photos, videos or documents here, or a folder.
clean-formats = JPEG, PNG, WebP, HEIC, MP4, MOV, PDF, Word, Excel, PowerPoint, OpenDocument
clean-choose = Choose files
clean-nothing-sent = Files are read on this computer. Nothing is sent.
clean-truncated = Vestige shows the first 200 files only.
clean-button = { $count ->
    [0] Nothing to clean
    [one] Clean 1 file
   *[other] Clean { $count } files
}
clean-button-one = Clean this file
clean-busy = Cleaning…
clean-nothing-to-do = Nothing left to remove in these files.
clean-nothing-readable = Vestige could not read these files: see each one above.
clean-copy-note = A clean copy is saved next to each file. The original is not changed.
clean-clear = Clear the list
clean-remove-file = Remove { $name } from the list
clean-group-place = This photo says where it was taken.
clean-group-place-doc = It holds a place: a GPS position or a city.
clean-group-place-video = This video says where it was filmed.
clean-group-dates = It says when it was made and changed.
clean-group-device = It names the camera, phone or computer.
clean-group-people = { $count ->
    [one] It contains a name.
   *[other] It contains names: { $count } found.
}
clean-group-software = It says which programs edited it.
clean-group-thumbnail = It holds a small hidden copy of the image.
clean-group-comments = It has comments or notes.
clean-group-changes = It has tracked changes. They stay in the copy, signed “Author”, with no date.
clean-group-versions = It keeps older versions of itself.
clean-group-extras = It contains other hidden content.
clean-group-download = Windows remembers where you downloaded it.
clean-group-colour = It has a colour profile. Vestige keeps it.
clean-nothing-found = Nothing personal found in this file.
clean-place-text = Where: { $place } (text only, no map)
clean-col-group = What
clean-col-field = Field
clean-col-value = Value
clean-col-where = In the file
clean-col-copy = In the clean copy
clean-will-remove = Will be removed
clean-removed = Removed
clean-kept = Kept
clean-not-removable = Not removed
clean-done = Clean copy saved: { $name }
clean-done-demo = Clean copy made (demo: nothing written).
clean-verified = Checked again: nothing left that Vestige can remove.
clean-kept-count = { $count ->
    [one] 1 detail kept or not removed (see the table).
   *[other] { $count } details kept or not removed (see the table).
}
clean-name-place = Place
clean-name-dates = Dates
clean-name-device = Device
clean-name-people = Names
clean-name-software = Programs
clean-name-thumbnail = Hidden copy
clean-name-comments = Comments
clean-name-changes = Tracked changes
clean-name-versions = Older versions
clean-name-extras = Other content
clean-name-download = Downloaded from
clean-name-colour = Colour profile
# Labels Clean a file writes in English (I18n::clean_text). Raw names from the file stay as they are.
clean-t-gps = GPS position
clean-t-after-image = Data after the image
clean-t-zip-dates = ZIP entry dates
clean-t-zip-comment = ZIP comment
clean-t-zip-extras = ZIP extra fields
clean-t-comment-author = Comment author
clean-t-comments = Comments
clean-t-comment-data = Comment data
clean-t-rsid = Editing session ids (rsid)
clean-t-template = Attached template
clean-t-notes = Comments with their authors
clean-t-changes = Tracked changes
clean-t-markers = Comment markers
clean-t-revisions = Shared workbook revisions
clean-t-change-author = Tracked change author
clean-t-change-dates = Tracked change dates
clean-t-annotations = Annotations
clean-t-annotation-author = Annotation author
clean-t-attachments = Attached files
clean-t-form = Form
clean-t-updates = Incremental updates
clean-t-timed-track = Timed metadata track
clean-t-unknown-block = Unknown block (uuid)
clean-t-extra-block = Extra block (uuid)
clean-t-other-images = Other images stored after this one
clean-t-file-ids = File identifiers (new ones are made)
clean-t-program-data = Editing program data
clean-t-present = Present
clean-t-end-of-file = end of file
clean-t-end-of-file-in = { $x }: end of file
clean-t-doc-info = document information
clean-t-comment = comment
clean-t-trailer = trailer
clean-t-pages = pages
clean-t-document = document
clean-t-file = file
clean-t-created = Created
clean-t-modified = Modified
clean-t-class = class
clean-t-thumbnail = thumbnail { $x }
clean-t-custom-property = Custom property { $x }
clean-t-object = object { $x }
clean-t-credentials = Content credentials, { $x }
clean-t-colour = Colour profile, { $x }
clean-t-colour-class = Colour profile ({ $x })
clean-t-elsewhere = { $x } stored elsewhere
clean-t-compressed = { $x }: compressed text Vestige could not read
clean-t-parts-dated = { $count ->
        [one] { $countText } part dated
       *[other] { $countText } parts dated
    }
clean-t-parts = { $count ->
        [one] { $countText } part
       *[other] { $countText } parts
    }
clean-unsupported = Vestige cannot read this kind of file yet.
clean-too-big = This file is too big for Vestige to clean.
clean-unreadable = Vestige could not read this file. It may be damaged.
clean-not-found = File not found. It may have been moved or deleted.
clean-encrypted = This file is protected by a password. Vestige does not clean it.
clean-not-writable = Vestige cannot write next to this file.
clean-failed = Could not clean this file safely. No copy was saved.
clean-limits-title = What Vestige cannot remove
clean-limit-visible = What you can see: faces, places, text in the picture, watermarks.
clean-limit-colour = Colour profiles are kept, so colours stay right.
clean-limit-copies = Other copies (cloud, email, backups) and the file name do not change.
clean-limit-pdf = PDF pages, notes, forms and attached files stay as they are.
clean-limit-office = Tracked changes are kept, not accepted or rejected for you. Their names become “Author” and their dates are removed.
clean-limit-video = Videos: a track of timed data stays. Some cameras record their path there.
clean-limit-download = Windows still warns that the copy came from the internet. The web addresses are removed.

## Traffic on My computer (docs/design/traffic.md)
conn-tab-traffic = Dashboard
traffic-ask-title = Watch what your programs do
traffic-ask-body = While you watch, Vestige looks every 2 seconds at which programs use the internet. It stops when you click Stop, leave this page, or after 60 minutes.
traffic-ask-private = Nothing is saved or sent. Vestige makes no request for this.
traffic-ask-private-saved = Only the daily summary you chose to keep is saved, on this computer. Nothing is sent.
traffic-limits-title = Limits
traffic-ask-windows = On Windows, Vestige shows how busy each program is, and the data of the whole computer. Data per program needs packet capture, which you can add yourself in Advanced.
traffic-ask-linux = On Linux, Vestige also counts the data of each program. This is not yet confirmed on a real Linux computer.
traffic-start = Start watching
traffic-stop = Stop
traffic-again = Start again
traffic-watching = Watching, { $minutes } min
traffic-topbar = Watching traffic
topbar-demo = Demo: made-up data
traffic-waiting = Waiting for the first reading…
traffic-stopped-limit = Watching stopped after 60 minutes.
traffic-error = Vestige could not read the connections.
traffic-summary-title = What is happening
traffic-now-look = { $count ->
    [one] { $count } program is worth a look. This does not mean it is bad.
   *[other] { $count } programs are worth a look. This does not mean they are bad.
}
traffic-now-none = No program is using the internet right now.
traffic-now-active = { $count ->
    [one] { $count } program is using the internet right now.
   *[other] { $count } programs are using the internet right now.
}
traffic-seen-programs = { $count ->
    [one] Since you started, { $count } program went on the internet.
   *[other] Since you started, { $count } programs went on the internet.
}
traffic-seen-servers = { $count ->
    [one] They talked to { $count } server.
   *[other] They talked to { $countText } servers.
}
traffic-seen-countries = { $count ->
    [one] These servers are in { $count } country.
   *[other] These servers are in { $count } countries.
}
traffic-first-time = { $count ->
    [one] { $count } program went on the internet for the first time since you started.
   *[other] { $count } programs went on the internet for the first time since you started.
}
traffic-busy-help = A busy program is often a video, an update or a backup.
traffic-computer-title = This computer
traffic-total = About { $received } received and { $sent } sent since you started.
traffic-total-wait = The total shows after the second reading.
traffic-total-note = Counted on the busiest network connection, so a VPN is not counted twice.
traffic-chart-label = Data over time. Highest bar: { $received } received, { $sent } sent.
traffic-chart-caption = Each bar is { $secs } seconds.
traffic-programs-title = Programs
traffic-empty = No program has used the internet yet.
traffic-activity-idle = Idle
traffic-activity-quiet = Quiet
traffic-activity-active = Active
traffic-activity-busy = Busy
traffic-first-time-tag = First time
traffic-first-time-help = First time on the internet since you started watching.
traffic-data = About { $received } received, { $sent } sent
traffic-connections = Open connections: { $open } · New: { $new }
traffic-countries = Countries: { $names }
traffic-servers-title = Servers
traffic-servers-more = { $count } more not shown.
traffic-server-times = First seen { $first }, last seen { $last }
traffic-server-open = Open now
traffic-large-upload = Sent more than 50 MB since you started. A backup or a video call can do this.
traffic-filter = Show
traffic-filter-all = All
traffic-filter-now = In use now
traffic-filter-look = Worth a look
traffic-filter-first = First time
traffic-sort = Sort by
traffic-sort-activity = Activity
traffic-sort-data = Data
traffic-sort-name = Name
traffic-limits-linux = Counted: TCP connections and the network connection. Not counted: UDP, which some video calls use, and connections shorter than 2 seconds.
traffic-limits-windows = On Windows, activity comes from connections: the open ones and the new ones. Data per program needs packet capture, in Advanced.
traffic-capped = The list is full. Vestige stopped adding programs or servers.
traffic-memory = Kept in memory only. Stop or leaving this page erases it.
traffic-memory-saved = Your settings also save a summary per day or program names. You can turn this off in Settings.
traffic-first-time-ever = { $count ->
    [one] { $count } program is new: Vestige never saw it on the internet before.
   *[other] { $count } programs are new: Vestige never saw them on the internet before.
}
traffic-first-time-ever-help = Vestige never saw this program on the internet before.
traffic-days-title = Past days
traffic-days-help = Saved by your choice in Settings. Never addresses or times.
traffic-days-empty = Nothing saved yet. A summary is added when you stop watching.
traffic-day-programs = { $count ->
    [one] { $count } program
   *[other] { $count } programs
}
traffic-day-line = New connections: { $new } · Servers: { $servers }
settings-traffic = Traffic
settings-traffic-keep = Save a summary per day
settings-traffic-keep-help = For each program: data used (Linux only), new connections, number of servers and countries. Never addresses or times. Encrypted on this computer. Off deletes them.
settings-traffic-keep-label = Keep the summaries
settings-traffic-keep-off = Off
settings-traffic-keep-days = { $count } days
settings-traffic-remember = Remember programs seen on the internet
settings-traffic-remember-help = Saves program names only, so Vestige can say when a program goes online for the first time. Off deletes the names.
settings-traffic-remember-note = Anyone who can open your Vestige data could see which programs you use.
settings-capture-title = Expert mode: packet capture
settings-capture-npcap = Npcap is installed on this computer.
settings-capture-libpcap = libpcap is installed on this computer.
settings-capture-missing = No capture library found. Vestige never installs one: expert mode needs Npcap (Windows) or libpcap (Linux), installed by you.
settings-capture = Allow packet capture
settings-capture-help = Off by default. When on, capture runs only while you watch Traffic, and stops with it.
settings-capture-notice = Packet capture sees every packet that goes through this computer’s network adapter. That includes the names of the sites you visit. Vestige reads only sizes, addresses, ports and DNS names. It keeps them in memory and never saves or sends them.
settings-capture-admin = Capture usually needs admin rights. With Npcap, the install option “Restrict Npcap driver’s access to Administrators only” decides it. On Linux, it needs root or capture rights. Vestige never asks for them itself.
traffic-capture-title = Packet capture
traffic-capture-starting = Starting packet capture…
traffic-capture-packets = { $count ->
    [one] Packet capture is on. { $count } packet read.
   *[other] Packet capture is on. { $count } packets read.
}
traffic-capture-data = All programs together, UDP included: about { $received } received and { $sent } sent.
traffic-capture-names = { $count ->
    [one] { $count } server got its name from a DNS answer.
   *[other] { $count } servers got their names from DNS answers.
}
traffic-capture-not-loaded = Vestige could not load the capture library.
traffic-capture-no-adapter = The capture library found no network adapter to open.
traffic-capture-needs-rights = The network adapter could not be opened. Capture usually needs admin rights.
traffic-capture-failed = Packet capture stopped because of an error.
traffic-capture-recorded = Demo: made-up packets, read by the same code. Nothing is captured.
traffic-capture-sees = Vestige reads only sizes, addresses, ports and DNS names. It never keeps what is inside a packet, and saves nothing.
traffic-capture-windows = On Windows, Vestige captures on one network adapter: the first one that is connected.
traffic-capture-names-note = Names come from the DNS answers this computer received. They can be wrong.
traffic-capture-on = Packet capture is on (expert mode).
traffic-stopped = Stopped
traffic-detail-basic = Detail level: Basic
traffic-detail-detailed = Detail level: Detailed
traffic-detail-help = Detailed needs packet capture, which you can add yourself in Advanced.
traffic-chart-received = Received
traffic-chart-sent = Sent
traffic-chart-whole = The whole computer, all programs together.
traffic-look-title = Worth a look
traffic-look-none = Nothing is worth a look so far.
traffic-programs-activity = On Windows, programs show activity: their open and new connections, not their data. Get more detail below to see data per program.
traffic-where-title = Where it goes
traffic-where-empty = No server placed yet.
traffic-where-line = { $servers ->
    [one] { $servers } server
   *[other] { $servers } servers
} · { $programs ->
    [one] { $programs } program
   *[other] { $programs } programs
}
traffic-where-note = Countries come from Vestige’s offline database: approximate, never proof. Very small countries may not show on the map; the list names them all.
traffic-map-credit = Map: Natural Earth (public domain).
traffic-map-label = { $count ->
    [one] World map: servers in { $count } country. The list next to it names it.
   *[other] World map: servers in { $count } countries. The list next to it names them.
}
traffic-servers-count = { $count ->
    [one] { $count } server
   *[other] { $count } servers
}
traffic-services-title = Services
traffic-services-note = Guessed from each server’s port. A port says what a server usually offers, not what it really did.
traffic-service-ports = Ports: { $ports }
service-secure-web = Secure web (HTTPS)
service-web = Web without encryption
service-dns = Name lookups (DNS)
service-secure-dns = Encrypted name lookups (DNS over TLS)
service-time = Clock time (NTP)
service-mail-send = Sending email (SMTP)
service-mail-read = Reading email (IMAP, POP3)
service-remote-shell = Remote access (SSH)
service-vpn = VPN
service-calls = Calls and video (STUN, TURN)
service-other = Other ports
traffic-events-title = What happened
traffic-events-none = Nothing new since you started watching.
traffic-filter-country = New country
traffic-event-first = First time on the internet: { $program }
traffic-event-look = Worth a look: { $program }
traffic-event-country = New country: { $country }, by { $program }
traffic-more-title = Get more detail
traffic-more-body = With a packet-capture library on this computer, the same cards fill with more:
traffic-more-1 = Data per program and per server, on Windows too.
traffic-more-2 = UDP traffic, such as calls and video, in the totals.
traffic-more-3 = Server names, read from the DNS answers this computer receives.
traffic-more-never = Vestige never installs it. It never downloads it or ships it. You install it yourself, from its official site.
traffic-more-windows = On Windows, the library is Npcap. Its free licence allows up to 5 computers and no redistribution.
traffic-more-open = Open the Npcap site
traffic-more-linux = On Linux, the library is libpcap, from your system’s packages. It is often already installed. Copy the command for your system into a terminal:
traffic-more-linux-ubuntu-new = Ubuntu 24.04 and newer, Debian 13
traffic-more-linux-ubuntu-old = Older Ubuntu and Debian
traffic-more-linux-fedora = Fedora
traffic-more-linux-arch = Arch Linux
traffic-more-then = Then turn on “{ $switch }” in Settings. Capture runs only while you watch.
traffic-more-turn-on = Turn on “{ $switch }” in Settings to use it. Capture runs only while you watch.
traffic-strip-label = Activity in the last { $seconds } seconds: busy { $busy ->
        [one] once
       *[other] { $busy } times
    }, active { $active ->
        [one] once
       *[other] { $active } times
    }, quiet { $quiet ->
        [one] once
       *[other] { $quiet } times
    }.

## Firewall on My computer (read-only, docs/design/traffic.md section 12)
conn-tab-firewall = Firewall
firewall-ask-title = Look at your firewall
firewall-ask-body = The firewall decides which connections are allowed. Vestige only reads its settings. It never changes them.
firewall-ask-button = Look at my firewall
firewall-refresh = Refresh
firewall-error = Vestige could not read the firewall settings.
firewall-title = Your firewall
firewall-rule-windows = Rule without a readable name
firewall-state-on = Your firewall is on.
firewall-state-partly = Your firewall is off for some types of network.
firewall-state-off-public = Your firewall is off for public networks, like a café or an airport.
firewall-state-off = Your firewall seems to be off.
firewall-state-unknown = Vestige cannot tell if your firewall is on.
firewall-inbound = { $count ->
    [one] { $count } rule lets other devices connect to this computer.
   *[other] { $countText } rules let other devices connect to this computer.
}
firewall-inbound-windows = Windows adds many of these rules itself.
firewall-inbound-help = Games, chat and file sharing often need this. Remove a rule only if you know what it is for.
firewall-needs-admin = Some settings can only be read by an administrator. Vestige does not ask for that.
firewall-never-changes = Vestige never changes a firewall rule.
firewall-profiles-title = Network types
firewall-profile-state = { $network }: { $state }
firewall-network-domain = Work network (domain)
firewall-network-private = Private network
firewall-network-public = Public network
firewall-on = On
firewall-off = Off
firewall-unknown = Unknown
firewall-blocks-inbound = Blocks incoming connections that no rule allows
firewall-allows-inbound = Allows incoming connections that no rule blocks
firewall-blocks-outbound = Blocks outgoing connections that no rule allows
firewall-rules-title = Rules
firewall-rules-none = No rule could be read.
firewall-rule-allow = Allows
firewall-rule-block = Blocks
firewall-rule-in = incoming
firewall-rule-out = outgoing
firewall-rule-off = turned off
firewall-rule-any-program = any program
firewall-rule-any-port = any port
firewall-rule-networks-all = all networks
firewall-filter-direction = Direction
firewall-filter-all = All
firewall-filter-in = Incoming
firewall-filter-out = Outgoing
firewall-tools-title = What Vestige found
firewall-tool-windows = Windows Firewall
firewall-tool-ufw-on = ufw: turned on
firewall-tool-ufw-off = ufw: turned off
firewall-tool-ufw-unknown = ufw: installed
firewall-tool-firewalld = firewalld, default zone: { $zone }
firewall-tool-nftables = nftables: { $state }
firewall-nft-starts = a configuration starts with the computer
firewall-nft-config = a configuration exists, not set to start with the computer
firewall-nft-starts-only = set to start with the computer
firewall-tools-none = No firewall tool was found in the usual places.
