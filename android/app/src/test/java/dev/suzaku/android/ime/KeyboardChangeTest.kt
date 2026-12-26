package dev.suzaku.android.ime

import org.junit.Assert.*
import org.junit.Test

class KeyboardChangeTest {
    private val original = KeyboardPreferences(
        settings = SuzakuImeSettings(autoCapitalization = false, numberRow = true),
        hand = SuzakuHand.LEFT,
        appearance = SuzakuAppearance(manual = SuzakuSkin.QINGLONG),
        revision = 153,
    )

    private fun parse(action: String, value: String) = ChatPlan.parse(arrayOf(action, value)) as KeyboardChange

    @Test fun reviewChangesOnlyTheNamedPreferenceAndCannotAdvanceItsRevision() {
        assertEquals(original.copy(hand = SuzakuHand.RIGHT), parse("hand", "right").preview(original))
        val settings = original.settings
        assertEquals(original.copy(settings = settings.copy(hapticFeedback = false)),
            parse("haptics", "off").preview(original))
        assertEquals(original.copy(settings = settings.copy(autoCapitalization = true)),
            parse("autocap", "on").preview(original))
        assertEquals(original.copy(settings = settings.copy(numberRow = false)),
            parse("numbers", "off").preview(original))
        assertEquals(original, parse("numbers", "on").preview(original))
        assertEquals(original, parse("theme", "qinglong").preview(original))
    }

    @Test fun dayAndNightAreOneProposalAndFixedColorsKeepThePair() {
        val pair = parse("themes", "baihu qinglong").preview(original)
        assertEquals(original.copy(appearance = original.appearance.copy(
            followSystem = true, light = SuzakuSkin.BAIHU, dark = SuzakuSkin.QINGLONG,
        )), pair)
        val fixed = parse("theme", "xuanwu").preview(pair)
        assertEquals(pair.copy(appearance = pair.appearance.copy(
            followSystem = false, manual = SuzakuSkin.XUANWU,
        )), fixed)
        val restored = parse("theme", "system").preview(fixed)
        assertEquals(pair.appearance.copy(manual = SuzakuSkin.XUANWU), restored.appearance)
        assertEquals(restored, parse("theme", "system").preview(restored))
    }

    @Test fun anInvalidBridgePayloadCannotFallBackToAPreferenceDefault() {
        for ((action, value) in listOf(
            "hand" to "", "hand" to "LEFT", "numbers" to "1", "haptics" to "toggle",
            "autocap" to " on", "theme" to "white", "themes" to "baihu", "theme" to "system\n",
            "themes" to "baihu  suzaku", "themes" to "system suzaku", "themes" to "baihu qinglong ",
            "themes" to "baihu\nsuzaku", "theme" to "xuanwu\u0000", "permission" to "on",
        )) assertNull("$action $value", ChatPlan.parse(arrayOf(action, value)))
        assertNull(ChatPlan.parse(arrayOf("hand", "left", "right")))
    }

    private fun chat() = SuzakuChat(
        SuzakuLanguagePair(), true, lookup = { _, _, _ -> null },
        parse = { if (it == "/hand right") arrayOf("hand", "right") else null },
        stop = {}, readPreferences = { original },
    ).apply { grant = AssistantAccess.Grant("test-slot", "synthetic", "openai-compatible", "one") }

    @Test fun oneCardCarriesOnlyDistinctValidatedChanges() {
        val record = arrayOf("settings", "numbers", "off", "hand", "full", "autocap", "on",
            "themes", "baihu xuanwu", "haptics", "off")
        val change = ChatPlan.parse(record) as KeyboardChange.Batch
        assertEquals(5, change.steps.size)
        assertEquals(original.copy(settings = SuzakuImeSettings(true, false, false), hand = SuzakuHand.FULL,
            appearance = original.appearance.copy(followSystem = true, light = SuzakuSkin.BAIHU,
                dark = SuzakuSkin.XUANWU)), change.preview(original))
        for (bad in listOf(
            arrayOf("settings"), arrayOf("settings", "numbers", "on"),
            arrayOf("settings", "hand", "right", "hand", "left"),
            arrayOf("settings", "theme", "suzaku", "themes", "baihu xuanwu"),
            arrayOf("settings", "haptics", "off", "clear", ""),
            arrayOf("settings", "haptics", "off", "tune", "quick"),
            arrayOf("settings", "hand", "full", "numbers", "on", "haptics"),
            arrayOf("settings", "numbers", "on", "haptics", "sometimes"),
            record + arrayOf("numbers", "on"),
        )) assertNull(ChatPlan.parse(bad))
    }

    @Test fun aSpokenCorrectionOnlyCarriesThePreviousModelProposalAndTheExplicitQuestions() {
        val owner = chat()
        owner.grant = owner.grant?.copy(directVoice = true)
        val first = "右手，加数字行，关闭振动"
        val second = "改为左手，其他照旧"
        owner.type(first)
        owner.send { _, turns -> assertArrayEquals(arrayOf(first), turns); 41L }
        owner.receive(41, arrayOf("ok", "已应用", "settings", "hand", "right", "numbers", "on", "haptics", "off"))
        val earlier = owner.plan
        assertTrue(earlier is KeyboardChange.Batch)
        assertNull(owner.answer)
        val speech = checkNotNull(owner.listen({}, {}))
        assertTrue(owner.hear(speech, VoiceUpdate(SuzakuVoicePhase.READY, second)))
        assertNull(owner.plan)
        owner.send { _, turns ->
            assertArrayEquals(arrayOf(first, "Proposed settings awaiting review: hand right, numbers on, haptics off", second), turns)
            42L
        }
        assertFalse(owner.receive(41, arrayOf("ok","old","hand","right")))
        owner.receive(42, arrayOf("ok","Review","settings","hand","left","numbers","on","haptics","off"))
        val corrected = owner.plan as KeyboardChange.Batch
        assertNotSame(earlier, corrected)
        assertEquals(SuzakuHand.LEFT, corrected.preview(original).hand)
        assertFalse(corrected.preview(original).settings.hapticFeedback)
        assertEquals(original, owner.preferences)
        assertFalse(owner.hear(speech, VoiceUpdate(SuzakuVoicePhase.READY, first)))
    }

    @Test fun theAppCanAskForClarificationButCannotReceiveOrPrepareADraftAction() {
        val owner = SuzakuChat(SuzakuLanguagePair(), false, settingsOnly = true,
            parse = { arrayOf("clear", "") }, lookup = { _, _, _ -> error("No lookup") }, stop = {})
        owner.editQuestion("/clear")
        owner.send { _, _ -> error("Offline command") }
        assertNull(owner.plan)
        owner.editQuestion("单手")
        owner.send { _, _ -> error("No chat permission") }
        assertNull(owner.plan)
        owner.grant = chat().grant
        owner.send { _, _ -> 71L }
        owner.receive(71, arrayOf("ok", "左手还是右手？"))
        assertEquals("左手还是右手？", owner.answer)
        assertNull(owner.plan)
        owner.editQuestion("左手")
        owner.send { _, turns -> assertArrayEquals(arrayOf("单手", "左手还是右手？", "左手"), turns); 72L }
        owner.receive(72, arrayOf("ok","OK","replace","should not be inserted"))
        assertNull(owner.plan)
        assertEquals(R.string.assistant_invalid, owner.notice)
        assertEquals("左手", owner.text)
    }

    @Test fun failedVoiceCorrectionsCannotLeaveApplyBehindAnErrorMessage() {
        for (outcome in listOf(
            VoiceUpdate(SuzakuVoicePhase.ERROR, error = R.string.voice_failed),
            VoiceUpdate(SuzakuVoicePhase.READY, "  "),
            VoiceUpdate(SuzakuVoicePhase.READY, "/hand left"),
        )) {
            val owner = chat()
            owner.type("right hand and no vibration")
            owner.send { _, _ -> 6L }
            assertTrue(owner.receive(6L, arrayOf("ok", "OK", "settings", "hand", "right", "haptics", "off")))
            assertNotNull(owner.plan)
            val turn = checkNotNull(owner.listen({}, {}))
            assertFalse(owner.hear(turn, outcome))
            assertNotNull(owner.notice)
            assertNull("An error must never conceal an actionable plan", owner.plan)
            assertNull(owner.answer)
            assertEquals("", owner.text)
            assertFalse(owner.hear(turn, VoiceUpdate(SuzakuVoicePhase.READY, "late")))
            owner.type("actually left")
            owner.send { _, turns ->
                assertEquals("Proposed settings awaiting review: hand right, haptics off", turns[1])
                assertEquals("actually left", turns[2])
                7L
            }
        }
    }

    @Test fun discardedOrStaleGroupsNeverBecomeTheNextPendingPlan() {
        for (stale in listOf(false, true)) {
            val owner = chat()
            owner.type("no haptics and right")
            owner.send { _, _ -> 1L }
            assertTrue(owner.receive(1L, arrayOf("ok", "OK", "settings", "haptics", "off", "hand", "right")))
            if (stale) owner.rejectPlan() else owner.dismissChange()
            assertNull(owner.plan)
            owner.type("show numbers")
            owner.send { _, turns -> assertArrayEquals(arrayOf("show numbers"), turns); 2L }
        }
    }

    @Test fun returningToTheLastValidQuestionClearsTheSizeWarning() {
        val owner = SuzakuChat(SuzakuLanguagePair(), false, settingsOnly = true, stop = {})
        val limit = "字".repeat(1024)
        assertTrue(owner.editQuestion(limit))
        assertFalse(owner.editQuestion(limit + "a"))
        assertEquals(R.string.assistant_limit, owner.notice)
        assertTrue(owner.editQuestion(limit))
        assertNull(owner.notice)
    }

    @Test fun commandsStayLocalAndReviewsCannotOutliveAnEdit() {
        val owner = chat()
        owner.type("/hand right")
        owner.send { _, _ -> error("a command never needs a provider") }
        assertEquals("/hand right", (owner.plan as KeyboardChange).command())
        owner.type("!")
        assertNull(owner.plan)
        owner.send { _, _ -> error("even a malformed command stays local") }
        assertNull(owner.plan)
        assertEquals(R.string.assistant_command_unknown, owner.notice)
        owner.previewCommand("/hand right")
        owner.rejectPlan()
        assertNull(owner.plan)
        assertEquals(R.string.keyboard_change_stale, owner.notice)
        assertEquals(original, owner.preferences)
    }

    @Test fun onlyANewRequestCanPickUpANewSetting() {
        var stored = original
        val owner = SuzakuChat(SuzakuLanguagePair(), true, lookup = { _, _, _ -> null },
            parse = { arrayOf("hand", "right") }, stop = {}, readPreferences = { stored })
        stored = stored.copy(hand = SuzakuHand.LEFT, revision = 8)
        owner.previewCommand("/hand right")
        assertEquals(stored, owner.preferences)
        owner.dismissChange()
        stored = stored.copy(hand = SuzakuHand.FULL, revision = 9)
        owner.grant = AssistantAccess.Grant("test-slot", "synthetic", "openai-compatible", "one")
        owner.type("move right")
        owner.send { _, _ -> 10L }
        val sent = stored
        stored = stored.copy(revision = 11)
        assertTrue(owner.receive(10, arrayOf("ok", "Updated", "hand", "right")))
        assertEquals(sent, owner.preferences)
        assertNotEquals(stored, owner.preferences)
        assertNull(owner.answer)
    }

    @Test fun neitherTheSettingsSnapshotNorTheReviewDecisionIsSentToTheModel() {
        val owner = chat()
        owner.type("right handed")
        owner.send { _, turns ->
            assertArrayEquals(arrayOf("right handed"), turns)
            7L
        }
        assertTrue(owner.receive(7, arrayOf("ok", "Already done", "hand", "right")))
        assertEquals("/hand right", (owner.plan as KeyboardChange).command())
        owner.dismissChange()
        assertNull(owner.plan)
        assertEquals(R.string.keyboard_change_kept, owner.notice)
        assertFalse(owner.receive(7, arrayOf("ok", "Again", "hand", "right")))
        owner.type("other side")
        owner.send { _, turns ->
            assertArrayEquals(arrayOf("right handed", "Already done", "other side"), turns)
            8L
        }
        assertTrue(owner.receive(8, arrayOf("ok", "/hand left")))
        assertNull(owner.plan)
        owner.type("request")
        owner.send { _, _ -> 9L }
        owner.cancel()
        assertFalse(owner.receive(9, arrayOf("ok", "Done", "hand", "full")))
        assertNull(owner.plan)
        assertEquals(original, owner.preferences)
    }
}
