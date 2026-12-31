# Maille's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Maille has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Po shikohet posta juaj…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Arkivoji të gjitha
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Hap { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } tjetër:
       *[other] { $n } të tjerë:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Kutia postare
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Dërgues të rinj
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] dhe { $n } email tjetër
       *[other] dhe { $n } emaile të tjera
    }
# { $name } is a person or a company.
mcp-view-blocked = U bllokua { $name }
mcp-view-left-list = U çabonuat nga { $name }
# Maille is asking in a small window of its own.
mcp-view-answer-there = Përgjigjuni te dritarja e Maille-s.
# The user said no there.
mcp-view-nothing-changed = Nuk ndryshoi asgjë.
mcp-view-mailbox-empty = Nuk ka mbetur asgjë në këtë kuti postare.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Gjithçka u krye
mcp-view-nothing-left = Këtu nuk ka mbetur asgjë.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } email kthehet më vonë.
       *[other] { $n } emaile kthehen më vonë.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = U arkivua: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } kthehet { $when }
mcp-view-archived-all =
    { $n ->
        [one] U arkivua { $n } email
       *[other] U arkivuan { $n } emaile
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Disa emaile nuk u arkivuan dot.
mcp-view-file-opened = { $file } është hapur në kompjuterin tuaj.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Përgjigju emailit që zgjodha te lista e Maille-s
# The assistant's app can't take that message.
mcp-view-ask-yourself = Kërkojeni në bisedë përgjigjen për këtë email.
mcp-view-opening = Po hapet…
mcp-view-cut = Pjesa tjetër e këtij emaili është në Maille.

## The draft

mcp-view-writing = Po shkruhet skica…
mcp-view-no-subject = Pa subjekt
# For screen readers: the text field.
mcp-view-draft-text = Teksti i skicës
# { $address } is the account it is sent from.
mcp-view-from = Nga { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Hiq { $name }
# A button, for screen readers and as a tooltip: opens the draft in Maille's composer.
mcp-view-open-in-maille = Hap në Maille
mcp-view-opened-in-maille = E hapur në hartuesin e Maille-s.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Redakto këtu
# Under the text: what Maille adds below it.
mcp-view-signed-quoted = Nënshkrimi dhe mesazhi i cituar vendosen më poshtë.
mcp-view-signed = Nënshkrimi vendoset më poshtë.
mcp-view-quoted = Mesazhi i cituar vendoset më poshtë.
# What became of the draft.
mcp-view-made = Skica u krijua dhe gjendet në Maille.
# This account doesn't let assistants ask to send.
mcp-view-send-from-maille = Skica u krijua. Dërgojeni nga Maille.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Skica u krijua. Dërgojeni nga Maille në kompjuterin tuaj.
mcp-view-edits = Ndryshimet tuaja shkojnë bashkë me mesazhin. Nëse e hapni, ato ruhen në Maille.
mcp-view-edited = Ndryshuar këtu
mcp-view-confirm-there = Në pritje të konfirmimit tuaj në Maille…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = U konfirmua: Maille po e dërgon.
mcp-view-sent = U dërgua.
mcp-view-not-sent = Nuk u dërgua.
mcp-view-deleted = Skica u fshi.
mcp-view-gone = Kjo skicë është dërguar, fshirë ose hapur në Maille.
mcp-view-scheduled = Planifikuar në Maille: anulojeni atje për ta ndryshuar.
# The draft was changed in Maille or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Ndërkohë kjo skicë ka ndryshuar diku tjetër.
mcp-view-see-theirs = Shiko të renë
mcp-view-keep-mine = Mbaj timen

## When something doesn't work

mcp-view-failed = Nuk funksionoi. Provoni përsëri pas pak, ose bëjeni në Maille.
mcp-view-error-level = Kjo llogari nuk e lejon këtë. Mund ta ndryshoni te Preferencat › Asistentët MCP.
mcp-view-error-busy = Maille është i zënë. Provoni përsëri pas pak.
mcp-view-error-too-many = Shumë kërkesa njëherësh. Provoni përsëri pas një minute.
mcp-view-error-asking = Maille po ju pyet për diçka tjetër. Përgjigjuni asaj më parë.
mcp-view-error-open = Në Maille është hapur diçka tjetër. Përfundojeni ose mbylleni më parë.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Askush nuk pret më përgjigje atje.
