# A mailto: link opened from another app.
system-mailto-invalid = Αυτός ο σύνδεσμος email δεν είναι έγκυρος.
system-mailto-busy = Ολοκληρώστε ή κλείστε το μήνυμα που γράφετε και ανοίξτε ξανά τον σύνδεσμο.
system-link-not-found = Το Maille δεν βρήκε αυτό το email στους λογαριασμούς σας.
system-link-not-understood = Το Maille δεν μπορεί να ανοίξει αυτόν τον σύνδεσμο.
system-eml-unreadable = Το Maille δεν μπορεί να ανοίξει το { $name }: δεν είναι email που μπορεί να διαβάσει.
system-eml-too-big = Το { $name } είναι πολύ μεγάλο για να ανοίξει ως email.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Άνοιγμα
system-notification-archive = Αρχειοθέτηση
system-notification-mark-read = Σήμανση ως αναγνωσμένου
system-notification-trash = Διαγραφή
system-notification-mark-read-failed = Δεν ήταν δυνατή η σήμανση του μηνύματος ως αναγνωσμένου.
system-notification-archive-failed = Δεν ήταν δυνατή η αρχειοθέτηση του μηνύματος.
system-notification-trash-failed = Δεν ήταν δυνατή η διαγραφή του μηνύματος.
system-notification-code-copied = Ο κωδικός επαλήθευσης αντιγράφηκε
system-notification-code-failed = Δεν ήταν δυνατή η αντιγραφή του κωδικού.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Το Maille δεν μπορεί να κρατήσει τα μη απεσταλμένα μηνύματά σας: δεν μπορεί να διαβάσει το κλειδί του στην Κλειδοθήκη. Κάντε ξανά έξοδο για να κλείσει και να χαθούν.
        [windows] Το Maille δεν μπορεί να κρατήσει τα μη απεσταλμένα μηνύματά σας: δεν μπορεί να διαβάσει το κλειδί του στη Διαχείριση διαπιστευτηρίων. Κάντε ξανά έξοδο για να κλείσει και να χαθούν.
       *[linux] Το Maille δεν μπορεί να κρατήσει τα μη απεσταλμένα μηνύματά σας: δεν μπορεί να διαβάσει το κλειδί του στην κλειδοθήκη. Κάντε ξανά έξοδο για να κλείσει και να χαθούν.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Το άνοιγμα κατά τη σύνδεση λειτουργεί από το Maille.app.
system-login-item-needs-macos-13 = Το άνοιγμα κατά τη σύνδεση χρειάζεται macOS 13 ή νεότερο.
system-login-item-unavailable = Το άνοιγμα κατά τη σύνδεση δεν είναι διαθέσιμο.
system-login-item-refused-macos = Το macOS δεν επέτρεψε στο Maille να ανοίγει κατά τη σύνδεση. Ελέγξτε τις Ρυθμίσεις συστήματος › Γενικά › Στοιχεία σύνδεσης.
system-login-item-off-failed = Δεν ήταν δυνατή η απενεργοποίηση του ανοίγματος κατά τη σύνδεση.
system-login-item-macos-only = Το άνοιγμα κατά τη σύνδεση είναι διαθέσιμο μόνο στο macOS προς το παρόν.
# Linux.
system-login-item-no-settings-folder = Δεν βρέθηκε ο φάκελος ρυθμίσεών σας.
system-login-item-no-program = Δεν βρέθηκε το αρχείο προγράμματος του Maille.
system-login-item-save-failed = Δεν ήταν δυνατή η αποθήκευση του στοιχείου σύνδεσης.

# Linux: making Maille the app for email links.
system-mail-app-not-installed = Το Maille δεν είναι εγκατεστημένο για αυτή την επιφάνεια εργασίας.
system-mail-app-failed = Δεν ήταν δυνατό να οριστεί το Maille ως προεπιλεγμένη εφαρμογή αλληλογραφίας.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Maille. $n is the unread count.
system-taskbar-unread = { $n } μη αναγνωσμένα

# Maille › About Maille: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Το Maille είναι ελεύθερο λογισμικό με την άδεια GNU General Public License v3.0 ή νεότερη, ΧΩΡΙΣ ΚΑΜΙΑ ΑΠΟΛΥΤΩΣ ΕΓΓΥΗΣΗ. Ο πηγαίος κώδικάς του βρίσκεται στον παρακάτω σύνδεσμο. Βασίζεται στο GPUI και σε άλλες βιβλιοθήκες ανοιχτού κώδικα, η καθεμία με τη δική της άδεια.
system-about-source-code = Πηγαίος κώδικας
system-about-license = Άδεια
system-about-changelog = Αρχείο αλλαγών

# A mailbox that took more than a minute to load.
system-checking-too-slow = Ο διακομιστής αλληλογραφίας άργησε πολύ να απαντήσει. Κάντε ανανέωση για να δοκιμάσετε ξανά.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Άνοιγμα του Maille
tray-check = Έλεγχος για νέα μηνύματα
tray-quit = Έξοδος από το Maille
tray-still-running = Το Maille εκτελείται ακόμη
tray-still-running-detail = Ελέγχει για νέα μηνύματα και σας ειδοποιεί. Ανοίξτε ξανά το Maille για να επανέλθει το παράθυρο ή πατήστε { -mod }Q σε αυτό για έξοδο.
