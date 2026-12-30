# Typing, revising and delegating

English source · [简体中文参考](../zh-CN/development/writing-decisions.md) · [Architecture and module boundaries](architecture.md)

## What can change while a person is writing?

Typing speed and first-choice accuracy matter most when the person already
knows the words. A person may also be trying out a thought, asking for a
revision or correcting just one detail. An imperative sentence in a text
field can itself be the message. Typing “move it to Friday” gives Suzaku
text to compose. A request to change a calendar would require a separate
destination and permission. No such operation follows from ordinary typing.

| What the person does | Behavior in the development version | What stays under the person's control |
| --- | --- | --- |
| Type | Offer local conversions and, on eligible text with consent, model suggestions. Keep a literal route. | Choosing the words, the recipient and whether to insert them. |
| [Dictate on Android](../../android/assistant.md#dictate-a-sentence) | Android's speech service may process audio online. Ordinary dictation shows a transcript first. Inserting it keeps any unfinished spelling literally and appends the words. | Keep [Stop and the original caret line](../history/2026-12/keyboard-readback.md) in view as words arrive. Review, redo or cancel. Sending a spoken question directly to the assistant requires a separate opt-in. |
| Pick **明天** in `mingtianxiawuqu` | Keep **明天** beside the editable `xiawuqu` in Android. Immediate Backspace restores the original reading. | A later edit starts from the chosen words. An earlier answer cannot overwrite that choice. |
| Ask for a different ending | Work on one selected branch in the Android wheel or a bounded passage in **Write**. Returning to an earlier round does not send it again. | During quick typing, **Use** on the wheel asks the field to replace the spelling. In **Write**, **Use** edits the workspace. **Insert** or **Replace** requests a write to the original editor. Sending a message belongs to the receiving app. |
| Ask the assistant to change a setting | Show the proposed change for the current target. The phone can review a group of keyboard changes together. | A revision replaces the proposal. Only the reviewed action can be applied. Desktop Lese operations have their own admission and receipt rules. |

A second thumb can choose **你好** while the first holds **Append to draft**.
The writer has resolved `nihao`. The transcript is still available, but
the old press must end without writing it. The [two-thumb trial](../history/2026-12/keyboard-readback.md#when-append-becomes-insert)
checks that a new tap inserts the words exactly once.

**Insert** asks the original field to accept the whole draft once.
When **Write** takes over an unfinished spelling, the receiving app can
replace that spelling with the draft. For example, the field can show
`明天下午取` in place of `明天xiawuqu`, with **明天** appearing just once.

**Replace** appears when a writer would overwrite another unfinished
spelling or the selection in the receiving field. The selected text
stays in the app. The keyboard needs only its location. A press belongs to the
revision on screen. Suppose one thumb holds **Insert** while the other
adds a letter, then deletes it. The text looks the same, but the writer
has made another decision. Release should leave the draft alone.

An immediate refusal leaves **Write** open. Android can also dispatch a
write before the receiving app accepts it. Until that field reports a
selection change, the keyboard can offer **Check**. Open it to keep
working on that draft. Typing straight into the field instead starts
a fresh spelling and dismisses the offer. **Reinsert** sends the whole
passage again. Look at the field first. If it already contains the
first insertion, a second tap can append another copy. A late report
for the exact insertion must leave a newer workspace edit intact.

For example, a writer asks to insert `hello`, changes the passage to
`world` and asks again before the first cursor report arrives. Both
words have five letters. A move from 0 to 5 cannot identify which one
the field contains. Keep the later draft available for review. If the
destination changes while **Reinsert** is held, lifting the finger
must do nothing. The next deliberate press uses the reported position.
Changing fields or moving away from all expected write positions ends
the association. A person can move the caret to exactly the position
an edit would report. The position alone cannot distinguish the two.
The keyboard cannot tell whether the app saved or sent the text.

To interpret a [late cursor report](../history/2026-12/in-flight-edits.md#two-insertions-before-the-next-report),
the keyboard can compare the length of the current write with that of
the immediately preceding write to the same target. If several writes
have gone by, it cannot reconstruct the whole sequence.

For example, select the middle word in “A short note” and write “brief”.
The field can show “A brief note” before the keyboard hears about the
change. Someone who has already reopened the passage and started a new
revision should be able to finish it there. A delayed update must not
send the next letter to the middle of the note. A second insertion would
be a separate action. The first insertion did not give the keyboard
ongoing control of those words.

A useful display answers three questions at a glance. What will change?
Which text will stay? Can I keep typing now? The user need not learn
provider names or the difference between a worker and its host. Keep
settings and detailed evidence available to people who want them. Reserve
explanations in the typing path for decisions that affect the text, the
recipient, cost or the ability to undo. A clipped action and a successful
tap can occur together. Check [what was actually visible](../history/2026-12/reading-and-resuming.md)
as well as the resulting text.

The same five letters can belong to a different edit. During a
[turn of the screen](../history/2026-12/android-composition.md#when-the-caret-stays-put-through-a-turn),
the caret can stay after `nihao` while the app narrows the active spelling
to `hao`. Restoring all five letters would undo that decision. If the
whole spelling still belongs to the writer, it can remain editable.
A press held across the turn still ends without choosing a word.

Now consider [typing without a pause](../history/2026-12/android-composition.md#the-next-key-after-a-range-change).
Choose **你好** and type `hao` before the editor reports the first change.
The caret can again be at position 5 with the last three letters active.
This time the writer started a new spelling and should be able to
choose **好** straight away.

A reminder has a lifetime too. On Android 10, a message about the
previous field [covered the first swipe](../history/2026-12/in-flight-edits.md#a-reminder-from-the-previous-field)
in the next one. **Check** belongs with the draft it describes.
In the [same field after a settings change](../history/2026-12/in-flight-edits.md#the-first-word-after-a-keyboard-setting),
a success message could cover that same gesture. A brief check on the
assistant key leaves the next word available.

Feedback can tell you what just happened or what you can do next.
Those answers have different lifetimes. A [level change](../history/2026-12/in-flight-edits.md#saving-a-level-and-changing-services)
may succeed after the writer has moved to a different field. The check
would be misleading there. A restriction on a spelling should remain
visible for as long as it holds. After a service change, Quick typing
keeps the old spelling local. AI is available again for the next spelling.
If you bring the protected spelling into Write, the restriction follows
the whole draft. In the [editor check](../history/2026-12/in-flight-edits.md#when-a-number-becomes-a-word),
choosing **你** and adding `hao` left **你hao** local. After the writer
cleared that draft and explicitly requested a suggestion for `zai`, only
`zai` went to the test service.

Even in the same field, “current” can [stop being true](../history/2026-12/in-flight-edits.md#when-the-level-changes-again).
A writer can switch to Deep while a Quick review is open. Keep the text
and unrelated commands available. Retire the old level and its approval
together. Returning to the earlier level later is a new decision.

The words on the screen alone cannot tell someone what the next key
will do. With automatic completion on, `1` has only local choices.
Adding `book` can send `1book` after a pause. Keep the mode visible
and let the writer choose Local before that edit. No one should have
to learn a model's eligibility rules to make this decision.

A complete handoff includes the first ordinary action after it, such
as opening a list, scrolling it and choosing a word in the new field.

### When the person intervenes

A correction is evidence about the part that changed. It can leave the
larger goal intact. After a partial Pinyin choice in Android quick
typing, a conversion request uses only the remaining reading. Choosing
**Continue** on the quick typing wheel asks for a new ending. The
[last 256 code points of the chosen branch](../privacy.md) can include
the chosen words.

In **Write**, a conversion can change only the remaining reading.
The highlighted excerpt can include the words already chosen as context.
The wheel uses the same scope as the draft. **Recent** allows up to 256
Unicode code points in total. **Whole draft** allows up to 4,096 from
the workspace. Changing scope alone sends nothing.

Opening **Write**, reopening the keyboard or returning focus does not
grant a new model request. An ordinary undo, a cancelled reply, an accepted
suggestion and a confirmed write each establish different facts.

Take an invitation. In a [controlled Android trial](../history/2026-12/in-flight-edits.md#changing-thursday-to-friday),
the writer changed Thursday to Friday while waiting for an ending.
The first answer lost its place. One more tap asked for a continuation
of the corrected draft. The author could adopt “for lunch”, undo that
addition and insert the invitation with Friday intact. Nobody had to
retype the date or leave the keyboard. Both requests used English
and controlled replies. The second reply still offered Thursday first.
Only the suggestion matching the new opening qualified. This shows
that a correction survives. It tells us nothing about recognizing a
change of purpose, such as turning an invitation into a refusal.

### Handing a revision back to the assistant

**[R41](../functional-network.md#contract-relation-lookup) is a proposal.**
In the trial above, the writer tapped again. The next question is whether
a person could correct a date and leave an agreed task running. Suppose
the writer had asked for three endings. A change to Friday could keep
that request alive. Changing the invitation to a refusal would call
for a new decision. A doubt about the recipient could hold up delivery
while leaving all three drafts available.

The person could finish the text, hand back just the closing or stop.
What matters is who owns the next step, which words still stand, what
the assistant may do and when it must stop. Switching destinations,
a change of permission or an uncertain write calls for another decision.
The trial demonstrated no unattended work or permission to send.

A writing tool owns the document and can say whether it saved the edit.
Suzaku can account for the wording someone reviewed and the target of an
insertion. These responsibilities stay separate even when only one app
is visible. For example, a future request from a document editor could
ask for just the closing. A successful preview would leave the document
owner free to keep an intervening edit or reject the result.

The [current contracts](../functional-network.md#contract-relation-lookup)
give this idea some concrete limits. R10–R11 cover an isolated Lese
worker and its discovery. R12–R13 cover the Silvortex identity and task
gateway preview. Neither path provides general document access. On a
future Inazuma XR surface the act of pointing may change. The decision
still belongs to the wording the person saw in that destination.
There is no XR device acceptance for this proposal.

Judge the handoff by how often a person has to repeat a decision, retype
kept text, inspect an unexpected change or redo a step to continue. Record
whether a correction was easy to reverse and whether the person could
choose the next action without instructions. Automated selections establish
behavior only. They give no measure of human preference or comprehension.

## What changed our view

A K50 user could not find smart typing on the keyboard. The
[guide now starts at the star on the suggestion strip](../../android/smart-mode.md#start-on-the-keyboard).
In a separate [K50 trial with synthetic input](../history/2026-12/android-hybrid.md#redmi-k50-with-a-live-provider),
the service timed out on `wyzg`. A tap on **无欲则刚** finished the input
without a retry or a mode change. Someone can miss an available feature
or choose another route to finish a task. Neither observation tells us
which mode most people prefer.

The Android emulator showed a different trap. A complete **明天** and
the first two characters of **明天下午确实** both looked like **明天**.
Checking the list for duplicates missed the ambiguity on the actual
screen. A person needs enough information to tell those choices apart
before touching them.

At double text size on a screen 320 dp wide, the list contained every
character in **明日の予定を確認します。** but [cut off the bottom of the second line](../history/2026-12/keyboard-readback.md#when-the-last-line-gets-cut-off).
Size the row to fit the actual lines of text. Longer suggestions may
still need an ellipsis after two lines. In a separate example mixing
Chinese and English, a tap opened the whole sentence for review.
**Cancel** left `ni` in the field.

When the full sentence fits, **More ×2** can stand for two endings
that continue it. The same shortcut would be misleading if the missing
words changed the meaning. Keep a different opening or a question mark
visible in the group label. [Compare the two widths](../history/2026-12/in-flight-edits.md#a-whole-word-beside-a-shortened-lead)
before treating two choices as interchangeable.

On the Linux panel, a wider window once made a poetry reading disappear
and left a photography event in its place. The list itself had not
changed. [Following the words through the resize](../history/2026-12/in-flight-edits.md#keeping-a-candidate-in-view)
keeps the reader's place. A click that began before the change still
expires. It costs a fresh click to accept the words and no search to
find them again. A deliberate scroll sets a new reading position.

A person can also change their mind without changing the final pointer
position. [Dragging back over a single word](../history/2026-12/in-flight-edits.md#dragging-back-to-the-only-word)
used to insert it. Whether another page exists should not determine
whether a person can pull away from a choice.

On Android, a [short downward pull](../history/2026-12/keyboard-readback.md#pulling-on-a-word-without-opening-a-list)
once chose **你** when it was the only AI suggestion, or **你好** above
a dictation preview. In both cases the finger stayed inside the word
and no list could open. The same pull now leaves the spelling editable.
In the emulator, tapping **你好**, cancelling dictation and typing `n`
produced `你好n`. The writer kept the chosen word and left out the transcript.

A word needs room to be read before it can be chosen. A
[three-pixel strip](../history/2026-12/in-flight-edits.md#a-clickable-strip-with-no-readable-word)
in a short Linux window once inserted a word. The host had supplied a
valid choice and the click worked. That was precisely the problem.
When space is tight, use another column if each choice still fits.
Otherwise leave the keyboard available, remove the unreadable targets
and let the writer fold it to see the choices. An unfinished draft
should survive all three layouts.

A stable keyboard can use different amounts of space. A single short
preview used to cover as much of the editor as a wheel of alternatives.
Let that preview fit its words and keep the letter keys in place. When a
writer is comparing endings or asking for another round, leave room for
the choices to change without moving **Use** under a waiting finger.
The [screen measurements](../history/2026-12/reading-and-resuming.md#how-much-of-the-editor-a-preview-covers)
show how much text area this preserves in one case. They cannot tell us
how often a person taps the wrong word.

Can I still read the line I want help with? On a
[short screen](../history/2026-12/in-flight-edits.md#short-input-windows),
the editor reported that it was visible. Every key fit. The assistant
covered the whole line. Judge the two surfaces together, including
the moment a writer closes Help and tries to pick up the sentence.
A small panel earns its space by keeping the decision in view.

A person can withdraw one stroke without giving up the word. In a
[handwriting test](../history/2026-12/in-flight-edits.md#which-handwriting-choice-will-go-into-the-draft),
the keyboard kept highlighting `line` after a new stroke made `wave`
the word it would insert. Cancelling the stroke should keep `line`.
Finishing it can offer `wave`. If the choice changes while the writer
holds **Add to chat**, releasing the button cannot approve a different
word. Only that choice needs a fresh tap.
The rest of the draft stays put.

A writer can stop after seeing an option, choosing a word, inserting a
passage or sending a message. Each has a different outcome. Someone
quoting a sentence may want the literal words and no further suggestions.
A writer who has asked for help may want it to continue within the
agreed scope after a correction.
