package dev.suzaku.android.ime

import org.junit.After
import org.junit.Before
import org.junit.Test

/**
 * Stable AndroidJUnitRunner entry points. The named scenario bodies are
 * grouped by feature in Ime*Cases.kt. JUnit creates a new session per test.
 */
class SuzakuImeTest {
    private val ime = ImeTestSession()

    @Before fun openEditors() = ime.openEditors()
    @After fun closeEditors() = ime.closeEditors()

    // ImeAppearanceCases.kt
    @Test fun everyGuardianFollowsTheKeyboardAndCollapsedBubble() =
        ime.everyGuardianFollowsTheKeyboardAndCollapsedBubble()
    @Test fun keyboardSkinControlsPreserveTheDraftAndTheOtherTwoChoices() =
        ime.keyboardSkinControlsPreserveTheDraftAndTheOtherTwoChoices()
    @Test fun systemLightDarkTransitionsKeepPageAndHandWithTheSameEditor() =
        ime.systemLightDarkTransitionsKeepPageAndHandWithTheSameEditor()
    @Test fun compactPortraitKeepsTheToolsAndTheFirstLocalChoiceUsable() =
        ime.compactPortraitKeepsTheToolsAndTheFirstLocalChoiceUsable()
    @Test fun localPagingHasRoomForTwoChoicesWithTheSourceSwitchInEitherHand() =
        ime.localPagingHasRoomForTwoChoicesWithTheSourceSwitchInEitherHand()
    @Test fun continuousRotationWithTheNumberRowKeepsTheSameSpellingPageAndEditor() =
        ime.continuousRotationWithTheNumberRowKeepsTheSameSpellingPageAndEditor()
    @Test fun landscapeAssistantCanTypeOnEitherSideWithFiveRows() =
        ime.landscapeAssistantCanTypeOnEitherSideWithFiveRows()
    @Test fun bottomKeysStayClearOfSystemNavigationInBothLandscapeDirections() =
        ime.bottomKeysStayClearOfSystemNavigationInBothLandscapeDirections()
    @Test fun staggeredLettersKeepTheOuterHitsAndTheSameBottomRow() =
        ime.staggeredLettersKeepTheOuterHitsAndTheSameBottomRow()
    @Test fun hostActionsRemainLegibleAtOneHandWidthAndNeverMoveTheSpaceBar() =
        ime.hostActionsRemainLegibleAtOneHandWidthAndNeverMoveTheSpaceBar()

    // ImeAssistantCases.kt
    @Test fun localPracticeAiShortcutChangesFieldsWithoutCopyingTextOrGrantingAccess() =
        ime.localPracticeAiShortcutChangesFieldsWithoutCopyingTextOrGrantingAccess()
    @Test fun assistantPracticeIsSeparateFromTheProtectedTypingField() =
        ime.assistantPracticeIsSeparateFromTheProtectedTypingField()
    @Test fun keyboardHomeChatKeepsOriginalDraftAndLanguageUntilExplicitApply() =
        ime.keyboardHomeChatKeepsOriginalDraftAndLanguageUntilExplicitApply()
    @Test fun assistantCanReviewTypingLevelsWithoutTouchingTheEditorOrChangingRecipients() =
        ime.assistantCanReviewTypingLevelsWithoutTouchingTheEditorOrChangingRecipients()
    @Test fun keyboardCommandsFromHandwritingReturnToUsableKeys() =
        ime.keyboardCommandsFromHandwritingReturnToUsableKeys()
    @Test fun returningFromSettingsDoesNotRestartOrAdoptAnUnfinishedResult() =
        ime.returningFromSettingsDoesNotRestartOrAdoptAnUnfinishedResult()
    @Test fun assistantKeepsReadySmartChoicesOnlyOnTheOriginalDraft() =
        ime.assistantKeepsReadySmartChoicesOnlyOnTheOriginalDraft()
    @Test fun assistantCommandsAndHandwritingAreReviewedBeforeInsertion() =
        ime.assistantCommandsAndHandwritingAreReviewedBeforeInsertion()
    @Test fun staleChatActionsCannotReachOtherOrPrivateEditors() =
        ime.staleChatActionsCannotReachOtherOrPrivateEditors()
    @Test fun assistantUsesLocalWheelWithoutWritingToTheApp() = ime.assistantUsesLocalWheelWithoutWritingToTheApp()
    @Test fun aToolbarSlideDoesNotOpenSettingsOrDiscardTheAssistantMessage() =
        ime.aToolbarSlideDoesNotOpenSettingsOrDiscardTheAssistantMessage()

    // ImeBubbleCases.kt
    @Test fun draggingBothWaysKeepsTheFoldedButtonAtItsAccessibleLocation() =
        ime.draggingBothWaysKeepsTheFoldedButtonAtItsAccessibleLocation()
    @Test fun changingFieldsWhileFoldedOpensAFreshKeyboard() = ime.changingFieldsWhileFoldedOpensAFreshKeyboard()
    @Test fun foldingHandsTheLayoutToTheBubbleBeforeItsFirstFrame() =
        ime.foldingHandsTheLayoutToTheBubbleBeforeItsFirstFrame()
    @Test fun collapsedBubbleDragDoesNotClickAndRetainsTheOriginalDraft() =
        ime.collapsedBubbleDragDoesNotClickAndRetainsTheOriginalDraft()

    // ImeCandidateCases.kt
    @Test fun statusLabelsFitWithoutScrollingOrInheritingAWordAction() =
        ime.statusLabelsFitWithoutScrollingOrInheritingAWordAction()
    @Test fun threeShortLocalReadingsFitBeforeThePageControl() =
        ime.threeShortLocalReadingsFitBeforeThePageControl()
    @Test fun aLongSpellingLeavesRoomForItsOnlyCorrectionAndResetsOnEdit() =
        ime.aLongSpellingLeavesRoomForItsOnlyCorrectionAndResetsOnEdit()
    @Test fun aSharedEnglishOpeningRevealsTheEndingBeforeReview() =
        ime.aSharedEnglishOpeningRevealsTheEndingBeforeReview()
    @Test fun aLongLocalTailKeepsItsOwnPreviewBesideTwoConversions() =
        ime.aLongLocalTailKeepsItsOwnPreviewBesideTwoConversions()
    @Test fun pagingAndRotationKeepTheSpellingUntilTheSecondPageChoice() =
        ime.pagingAndRotationKeepTheSpellingUntilTheSecondPageChoice()
    @Test fun correctionsAndContinuationsRequireAChoiceInThisEditor() =
        ime.correctionsAndContinuationsRequireAChoiceInThisEditor()
    @Test fun scrollingAndTypingKeepsAnUnchangedSentenceWithinReach() =
        ime.scrollingAndTypingKeepsAnUnchangedSentenceWithinReach()
    @Test fun anOldPressCannotCommitTheNewLabelInTheSameSlot() = ime.anOldPressCannotCommitTheNewLabelInTheSameSlot()
    @Test fun smartChoicesUseTheRailWithoutMovingLocalKeysOrCommittingEarly() =
        ime.smartChoicesUseTheRailWithoutMovingLocalKeysOrCommittingEarly()
    @Test fun rawPinyinAndMisspellingsReachTheModelWithoutARequiredLocalMatch() =
        ime.rawPinyinAndMisspellingsReachTheModelWithoutARequiredLocalMatch()
    @Test fun shortAlternativesKeepModelOrderAndOpenTheSelectedWheelSlot() =
        ime.shortAlternativesKeepModelOrderAndOpenTheSelectedWheelSlot()
    @Test fun oneCandidateLaneKeepsBothThumbsInPlaceAcrossSourceChangesAndMixedReplies() =
        ime.oneCandidateLaneKeepsBothThumbsInPlaceAcrossSourceChangesAndMixedReplies()
    @Test fun switchingToInitialsKeepsTheDraftAndDropsLateModelChoices() =
        ime.switchingToInitialsKeepsTheDraftAndDropsLateModelChoices()
    @Test fun shortReadingsWaitForTheFinalLetterAndShareOneTapSelection() =
        ime.shortReadingsWaitForTheFinalLetterAndShareOneTapSelection()
    @Test fun smartPinyinAndRomajiUseOnlyThisDraftAndReviewBeforeReplacingTheSpelling() =
        ime.smartPinyinAndRomajiUseOnlyThisDraftAndReviewBeforeReplacingTheSpelling()

    // ImeClipboardCases.kt
    @Test fun aChangedClipboardNeverReplacesAnActiveSpellingOnTheFirstPaste() =
        ime.aChangedClipboardNeverReplacesAnActiveSpellingOnTheFirstPaste()
    @Test fun clipboardPasteKeepsTheSpellingAndCannotReadOrInsertOnASlideOff() =
        ime.clipboardPasteKeepsTheSpellingAndCannotReadOrInsertOnASlideOff()
    @Test fun clipboardNeverExpandsAnIntentOrUriAndHonoursEarlierSensitivityFlags() =
        ime.clipboardNeverExpandsAnIntentOrUriAndHonoursEarlierSensitivityFlags()
    @Test fun refreshingAClipboardPreviewCancelsTheOtherThumbAndNeverExposesANewSecret() =
        ime.refreshingAClipboardPreviewCancelsTheOtherThumbAndNeverExposesANewSecret()
    @Test fun clipboardActionsFitTheFirstFrameWithLongTextAndStayInsideTheirEditor() =
        ime.clipboardActionsFitTheFirstFrameWithLongTextAndStayInsideTheirEditor()
    @Test fun aClipboardTapNeverChoosesAnUnseenLocalConversion() =
        ime.aClipboardTapNeverChoosesAnUnseenLocalConversion()

    // ImeContinuationCases.kt
    @Test fun wheelContinuesTheChosenBranchAndBackRestoresSelectionWithoutWritingOrResending() =
        ime.wheelContinuesTheChosenBranchAndBackRestoresSelectionWithoutWritingOrResending()
    @Test fun singleLongContinuationHighlightsTheNewTextAndKeepsEarlierParagraphsLocal() =
        ime.singleLongContinuationHighlightsTheNewTextAndKeepsEarlierParagraphsLocal()
    @Test fun stoppingAContinuationNeverSharesTheUseTargetAcrossDifferentAnswerCounts() =
        ime.stoppingAContinuationNeverSharesTheUseTargetAcrossDifferentAnswerCounts()
    @Test fun slidingOffUseNeverCommitsEvenIfTheThumbReturns() = ime.slidingOffUseNeverCommitsEvenIfTheThumbReturns()
    @Test fun wheelPreviewsTheWholeReplacementAndOnlyApplyCommits() =
        ime.wheelPreviewsTheWholeReplacementAndOnlyApplyCommits()
    @Test fun switchingEndingsShowsTheNewWordsBeforeTheWheelScrolls() =
        ime.switchingEndingsShowsTheNewWordsBeforeTheWheelScrolls()
    @Test fun mixedWheelComparesSimilarTimesWithoutLosingTheThirdOption() =
        ime.mixedWheelComparesSimilarTimesWithoutLosingTheThirdOption()
    @Test fun englishOpeningKeepsTheTallerJapaneseEndingVisible() =
        ime.englishOpeningKeepsTheTallerJapaneseEndingVisible()
    @Test fun oneHandWheelKeepsTheHourBesideTheChangedMinutes() =
        ime.oneHandWheelKeepsTheHourBesideTheChangedMinutes()
    @Test fun longWheelSelectionReadsOnceAndPausesForManualReview() =
        ime.longWheelSelectionReadsOnceAndPausesForManualReview()
    @Test fun aClosedOrStaleWheelNeverWritesToAnEditor() = ime.aClosedOrStaleWheelNeverWritesToAnEditor()
    @Test fun theSecondPageWheelFollowsTheHandAndRestoresAfterRotation() =
        ime.theSecondPageWheelFollowsTheHandAndRestoresAfterRotation()

    // ImeDeletionCases.kt
    @Test fun holdingBackspaceStopsAtTheStartOfTheCurrentDraft() =
        ime.holdingBackspaceStopsAtTheStartOfTheCurrentDraft()
    @Test fun choosingWithTheOtherThumbCannotTurnHeldBackspaceIntoAnAppDeletion() =
        ime.choosingWithTheOtherThumbCannotTurnHeldBackspaceIntoAnAppDeletion()
    @Test fun backspaceDeletesOnlyTheSelectedRangeInEitherDirection() =
        ime.backspaceDeletesOnlyTheSelectedRangeInEitherDirection()
    @Test fun holdingBackspaceRemovesOneSelectionAndStopsBeforeItsNeighbour() =
        ime.holdingBackspaceRemovesOneSelectionAndStopsBeforeItsNeighbour()
    @Test fun changingSelectionDisarmsTheKeyHeldOverTheFormerCaret() =
        ime.changingSelectionDisarmsTheKeyHeldOverTheFormerCaret()
    @Test fun aRefusedRangeDeletionCannotFallThroughToSurroundingText() =
        ime.aRefusedRangeDeletionCannotFallThroughToSurroundingText()
    @Test fun aPeriodAndSpaceDoNotSplitTheNextWord() = ime.aPeriodAndSpaceDoNotSplitTheNextWord()
    @Test fun aCommaFinishingOneSpellingAndASpaceKeepTheNextWordTogether() =
        ime.aCommaFinishingOneSpellingAndASpaceKeepTheNextWordTogether()
    @Test fun immediatelyRetypingAfterAHostDeletionKeepsBothNeighbours() =
        ime.immediatelyRetypingAfterAHostDeletionKeepsBothNeighbours()
    @Test fun immediatelyRetypingAfterAnEmojiKeepsTheWholeNewWord() =
        ime.immediatelyRetypingAfterAnEmojiKeepsTheWholeNewWord()
    @Test fun immediatelyRetypingAfterASelectedRangeStartsOneNewWord() =
        ime.immediatelyRetypingAfterASelectedRangeStartsOneNewWord()
    @Test fun immediatelyRetypingAfterAReversedRangeStartsOneNewWord() =
        ime.immediatelyRetypingAfterAReversedRangeStartsOneNewWord()
    @Test fun aQuickDoubleBackspaceAndLetterKeepTheWholeNewWord() =
        ime.aQuickDoubleBackspaceAndLetterKeepTheWholeNewWord()
    @Test fun twoQuickBackspacesCanEraseBothWidthsBeforeAnOverlappingLetter() =
        ime.twoQuickBackspacesCanEraseBothWidthsBeforeAnOverlappingLetter()
    @Test fun threeQuickBackspacesLeaveBothNeighboursAndTheNewWordIntact() =
        ime.threeQuickBackspacesLeaveBothNeighboursAndTheNewWordIntact()
    @Test fun aBackspaceReportBetweenTheNextPressAndReleaseKeepsThatTap() =
        ime.aBackspaceReportBetweenTheNextPressAndReleaseKeepsThatTap()
    @Test fun aSecondCaretMoveBeforeTheNextReleaseStillDisarmsBackspace() =
        ime.aSecondCaretMoveBeforeTheNextReleaseStillDisarmsBackspace()
    @Test fun aDuplicateDeletionReportCannotProtectAnotherBackspace() =
        ime.aDuplicateDeletionReportCannotProtectAnotherBackspace()
    @Test fun individualLateBackspaceReportsCannotDetachTheFirstLetter() =
        ime.individualLateBackspaceReportsCannotDetachTheFirstLetter()
    @Test fun movingOnlyTheCaretCancelsAnEarlierBackspace() = ime.movingOnlyTheCaretCancelsAnEarlierBackspace()
    @Test fun appTextCanRepeatUntilTheUserMovesTheCaret() = ime.appTextCanRepeatUntilTheUserMovesTheCaret()

    // ImeEditorCases.kt
    @Test fun consecutiveTestEditorsWaitForWindowReleaseBeforeRelaunch() =
        ime.consecutiveTestEditorsWaitForWindowReleaseBeforeRelaunch()
    @Test fun aRetiredReleaseCannotFinishTheNextBackspaceAfterChangingLanguage() =
        ime.aRetiredReleaseCannotFinishTheNextBackspaceAfterChangingLanguage()
    @Test fun aLetterHeldAcrossAnEditorRestartNeedsAFreshTap() = ime.aLetterHeldAcrossAnEditorRestartNeedsAFreshTap()
    @Test fun theSameSpellingInAnotherFieldCannotAdoptAReleaseFromBeforeRestart() =
        ime.theSameSpellingInAnotherFieldCannotAdoptAReleaseFromBeforeRestart()
    @Test fun typingWithTheOtherThumbRetiresTheHostsPreviousCompletion() =
        ime.typingWithTheOtherThumbRetiresTheHostsPreviousCompletion()
    @Test fun movingTheCaretRetiresTheHostsPreviousCompletion() = ime.movingTheCaretRetiresTheHostsPreviousCompletion()
    @Test fun aFreshHostSuggestionPublishedDuringAnEditCanStillBeSelected() =
        ime.aFreshHostSuggestionPublishedDuringAnEditCanStillBeSelected()
    @Test fun noSuggestionsKeepsPinyinAndRomajiConversionWithoutPrediction() =
        ime.noSuggestionsKeepsPinyinAndRomajiConversionWithoutPrediction()
    @Test fun softKeysReplaceCompositionAndRespectEditorBoundaries() =
        ime.softKeysReplaceCompositionAndRespectEditorBoundaries()

    // ImeEnterCases.kt
    @Test fun enterChoosesOnlyTheFullyDisplayedFirstConversionAndNeverSends() =
        ime.enterChoosesOnlyTheFullyDisplayedFirstConversionAndNeverSends()
    @Test fun aRetiredEnterCannotAdoptAnAnswerThatArrivedAfterPress() =
        ime.aRetiredEnterCannotAdoptAnAnswerThatArrivedAfterPress()
    @Test fun heldEnterCannotFollowIdenticalAnswersAcrossSourcesOrEditors() =
        ime.heldEnterCannotFollowIdenticalAnswersAcrossSourcesOrEditors()
    @Test fun lateAnswerBetweenPressAndReleaseCannotBecomeATapOrAnEnterChoice() =
        ime.lateAnswerBetweenPressAndReleaseCannotBecomeATapOrAnEnterChoice()
    @Test fun finishingTheDraftWithTheOtherThumbDisarmsAHeldEditorAction() =
        ime.finishingTheDraftWithTheOtherThumbDisarmsAHeldEditorAction()
    @Test fun sendOnlyAppearsAfterTheDraftIsFinished() = ime.sendOnlyAppearsAfterTheDraftIsFinished()
    @Test fun enterWhileTheEditorIsVerifyingSpellingMustNotSend() =
        ime.enterWhileTheEditorIsVerifyingSpellingMustNotSend()
    @Test fun enterRequiresAnUnclippedAnswerAtBothEdgesOfThePress() =
        ime.enterRequiresAnUnclippedAnswerAtBothEdgesOfThePress()
    @Test fun repeatingAnAccessibilityClickBeforeSendPaintsOnlyFinishesTheSpelling() =
        ime.repeatingAnAccessibilityClickBeforeSendPaintsOnlyFinishesTheSpelling()
    @Test fun aSecondTapBeforeTheCheckMarkHasRepaintedCannotSend() =
        ime.aSecondTapBeforeTheCheckMarkHasRepaintedCannotSend()
    @Test fun movingOnlyTheCaretDisarmsAHeldSend() = ime.movingOnlyTheCaretDisarmsAHeldSend()
    @Test fun anImmediateEditByTheOtherThumbCannotSubmitAChangedField() =
        ime.anImmediateEditByTheOtherThumbCannotSubmitAChangedField()
    @Test fun aPlainLineBreakAfterTheOtherThumbsSpaceStillFollowsReleaseOrder() =
        ime.aPlainLineBreakAfterTheOtherThumbsSpaceStillFollowsReleaseOrder()

    // ImeHideCases.kt
    @Test fun slidingBackCancelsTheHideWithoutMovingTheKeysOrChoosingAnything() =
        ime.slidingBackCancelsTheHideWithoutMovingTheKeysOrChoosingAnything()
    @Test fun bothHorizontalDirectionsReturnToTheSameSpellingAndPage() =
        ime.bothHorizontalDirectionsReturnToTheSameSpellingAndPage()
    @Test fun windowTouchesCanHideTapTheFieldAndContinueTheSecondPage() =
        ime.windowTouchesCanHideTapTheFieldAndContinueTheSecondPage()
    @Test fun aTapOnTheDownArrowHidesWithoutFolding() = ime.aTapOnTheDownArrowHidesWithoutFolding()
    @Test fun keysAndPageSwipesKeepTheirOwnGestures() = ime.keysAndPageSwipesKeepTheirOwnGestures()
    @Test fun anotherFieldCannotAcquireTheHiddenSpellingEvenIfItsTextMatches() =
        ime.anotherFieldCannotAcquireTheHiddenSpellingEvenIfItsTextMatches()
    @Test fun movingTheCaretOrRemovingTheUnderlineLeavesTheLettersAlone() =
        ime.movingTheCaretOrRemovingTheUnderlineLeavesTheLettersAlone()
    @Test fun systemBackCanReturnToTheSameSpellingWithoutCreatingABubble() =
        ime.systemBackCanReturnToTheSameSpellingWithoutCreatingABubble()
    @Test fun refusingAnAnchorOrNeverAnsweringCannotOverwriteTheOldSpelling() =
        ime.refusingAnAnchorOrNeverAnsweringCannotOverwriteTheOldSpelling()
    @Test fun arrivingAfterTheNextLetterCannotReviveAHiddenDraft() =
        ime.arrivingAfterTheNextLetterCannotReviveAHiddenDraft()
    @Test fun aPrivateEditorGetsNoRestoreRequestAndKeepsItsLiteralText() =
        ime.aPrivateEditorGetsNoRestoreRequestAndKeepsItsLiteralText()
    @Test fun anUnsolicitedAnchorWhileHiddenCannotEndTheSavedSpelling() =
        ime.anUnsolicitedAnchorWhileHiddenCannotEndTheSavedSpelling()
    @Test fun rapidContinuationOnTheRestoredKeyboardNeedsNoAnimationDelay() =
        ime.rapidContinuationOnTheRestoredKeyboardNeedsNoAnimationDelay()
    @Test fun aPendingDialogCannotShowTheImeAndReopeningKeepsTheAttachedWindow() =
        ime.aPendingDialogCannotShowTheImeAndReopeningKeepsTheAttachedWindow()
    @Test fun slidingAwayFromHideOrTheLayoutShortcutLeavesTheDraftAndKeyboardInPlace() =
        ime.slidingAwayFromHideOrTheLayoutShortcutLeavesTheDraftAndKeyboardInPlace()

    // ImeLanguageCases.kt
    @Test fun languageMenusReturnToTheSameRowAcrossWritingAndAssistant() =
        ime.languageMenusReturnToTheSameRowAcrossWritingAndAssistant()
    @Test fun languageChangesKeepTheDraftAndCancelThePreviousThumb() =
        ime.languageChangesKeepTheDraftAndCancelThePreviousThumb()
    @Test fun choosingLanguagesNeverMovesTheAssistantOrTheDraft() =
        ime.choosingLanguagesNeverMovesTheAssistantOrTheDraft()
    @Test fun cancellingTheKeyboardPickerDoesNotTransferPageTwoToAnIdenticalField() =
        ime.cancellingTheKeyboardPickerDoesNotTransferPageTwoToAnIdenticalField()
    @Test fun theKeyboardPickerCannotReplayARequestOrOfferAnAnswerInTheNextField() =
        ime.theKeyboardPickerCannotReplayARequestOrOfferAnAnswerInTheNextField()
    @Test fun holdingTheGlobeOpensOnlyThePickerAndIsCancelledOnLayoutChange() =
        ime.holdingTheGlobeOpensOnlyThePickerAndIsCancelledOnLayoutChange()
    @Test fun aHeldSourceSwitchCannotFollowTheUserIntoAnotherEditor() =
        ime.aHeldSourceSwitchCannotFollowTheUserIntoAnotherEditor()
    @Test fun slidingOffTheLanguageKeyOrAnOptionKeepsTheCurrentPageAndPreferredPair() =
        ime.slidingOffTheLanguageKeyOrAnOptionKeepsTheCurrentPageAndPreferredPair()

    // ImeOverlapCases.kt
    @Test fun punctuationAfterUnconvertedTextDoesNotEndTheNextReading() =
        ime.punctuationAfterUnconvertedTextDoesNotEndTheNextReading()
    @Test fun aLiteralSpaceAndAnImmediateLetterKeepTheNextReadingEditable() =
        ime.aLiteralSpaceAndAnImmediateLetterKeepTheNextReadingEditable()
    @Test fun erasingTheLastLetterAndRetypingKeepsTheNewReadingEditable() =
        ime.erasingTheLastLetterAndRetypingKeepsTheNewReadingEditable()
    @Test fun finishingAnUnconvertedSpellingAndRetypingStartsTheNextReading() =
        ime.finishingAnUnconvertedSpellingAndRetypingStartsTheNextReading()
    @Test fun fastSelectionInAConversionsOnlyFieldRetainsTheNewReading() =
        ime.fastSelectionInAConversionsOnlyFieldRetainsTheNewReading()
    @Test fun aFreshSmartReadingAfterAcceptingAWordUsesOnlyTheNewLetters() =
        ime.aFreshSmartReadingAfterAcceptingAWordUsesOnlyTheNewLetters()
    @Test fun tappingALocalWordAndTypingWithTheOtherThumbKeepsBothInReleaseOrder() =
        ime.tappingALocalWordAndTypingWithTheOtherThumbKeepsBothInReleaseOrder()
    @Test fun typingBeforeChoosingTheLocalWordFollowsTheNewSpelling() =
        ime.typingBeforeChoosingTheLocalWordFollowsTheNewSpelling()
    @Test fun aFreshHostWordReleasedBeforeALetterReachesTheEditorExactlyOnce() =
        ime.aFreshHostWordReleasedBeforeALetterReachesTheEditorExactlyOnce()
    @Test fun typingFirstDisarmsTheWordBeneathTheOtherThumb() = ime.typingFirstDisarmsTheWordBeneathTheOtherThumb()
    @Test fun tappingASmartWordAndTypingWithTheOtherThumbKeepsBothInReleaseOrder() =
        ime.tappingASmartWordAndTypingWithTheOtherThumbKeepsBothInReleaseOrder()
    @Test fun releasingAnOldWordCannotAskForTheEditedSpellingInManualMode() =
        ime.releasingAnOldWordCannotAskForTheEditedSpellingInManualMode()
    @Test fun holdingASmartWordThroughTheLongPressOpensReviewOnlyOnce() =
        ime.holdingASmartWordThroughTheLongPressOpensReviewOnlyOnce()
    @Test fun liftingOffALocalChoiceKeepsThePinyinUntilAnIntentionalTap() =
        ime.liftingOffALocalChoiceKeepsThePinyinUntilAnIntentionalTap()
    @Test fun liftingOffAnAiChoiceKeepsThePinyinWithoutResending() =
        ime.liftingOffAnAiChoiceKeepsThePinyinWithoutResending()
    @Test fun aClippedShortChoiceRequiresReviewBeforeItCanWrite() =
        ime.aClippedShortChoiceRequiresReviewBeforeItCanWrite()
    @Test fun tappingTheCutEdgeOfALocalChoicePreviewsItWithoutWriting() =
        ime.tappingTheCutEdgeOfALocalChoicePreviewsItWithoutWriting()
    @Test fun clickingAPartiallyVisibleLocalWordWithoutTouchStillRequiresReview() =
        ime.clickingAPartiallyVisibleLocalWordWithoutTouchStillRequiresReview()
    @Test fun aWordRevealedUnderTheFingerStillNeedsAReview() = ime.aWordRevealedUnderTheFingerStillNeedsAReview()

    // ImeRestartCases.kt
    @Test fun restartingTheSameEditorKeepsThePinyinAndCandidates() =
        ime.restartingTheSameEditorKeepsThePinyinAndCandidates()
    @Test fun theRetiringPageIsReadOnlyAndExpiresIfThereIsNoReplacement() =
        ime.theRetiringPageIsReadOnlyAndExpiresIfThereIsNoReplacement()
    @Test fun aLateCloseKeepsTheReadOnlyPageUntilTheEditorIsVerified() =
        ime.aLateCloseKeepsTheReadOnlyPageUntilTheEditorIsVerified()
    @Test fun finishingTheReadOnlyPageMustNeverDispatchSend() = ime.finishingTheReadOnlyPageMustNeverDispatchSend()
    @Test fun rotationCannotAdoptIdenticalTextFromAnotherField() =
        ime.rotationCannotAdoptIdenticalTextFromAnotherField()
    @Test fun repeatedTurnsKeepTheJapaneseDraftEditable() = ime.repeatedTurnsKeepTheJapaneseDraftEditable()
    @Test fun rotationCanContinueAnExistingSpellingWithoutDuplicatingThePrefix() =
        ime.rotationCanContinueAnExistingSpellingWithoutDuplicatingThePrefix()

    // ImeSettingsCases.kt
    @Test fun assistantKeyboardSettingsPreserveTheOriginalPageAndUpdateTheKeys() =
        ime.assistantKeyboardSettingsPreserveTheOriginalPageAndUpdateTheKeys()
    @Test fun assistantThemePairIsOneChangeAndKeepsBothChoicesAcrossAFixedTheme() =
        ime.assistantThemePairIsOneChangeAndKeepsBothChoicesAcrossAFixedTheme()
    @Test fun keyboardReviewsRetireOnRestoredSettingsAndChangedEditors() =
        ime.keyboardReviewsRetireOnRestoredSettingsAndChangedEditors()
    @Test fun modelKeyboardChangeNeedsARealConfirmationAndLocalChoicesStayLocal() =
        ime.modelKeyboardChangeNeedsARealConfirmationAndLocalChoicesStayLocal()
    @Test fun voiceCanRefineOneSettingsCardWithoutMovingTheOriginalComposition() =
        ime.voiceCanRefineOneSettingsCardWithoutMovingTheOriginalComposition()
    @Test fun aRestoredPreferenceRetiresBothSpokenCardsWithoutLosingThePage() =
        ime.aRestoredPreferenceRetiresBothSpokenCardsWithoutLosingThePage()
    @Test fun fullKeyboardSettingsCardKeepsTheKeysAndAppliesOneRevision() =
        ime.fullKeyboardSettingsCardKeepsTheKeysAndAppliesOneRevision()
    @Test fun keyboardReviewInLandscapeKeepsItsControlsVisibleAndLeavesNoStaleApply() =
        ime.keyboardReviewInLandscapeKeepsItsControlsVisibleAndLeavesNoStaleApply()

    // ImeSetupCases.kt
    @Test fun visibleAiKeyEnablesTypingInPlaceWithoutSendingTheLocalSpelling() =
        ime.visibleAiKeyEnablesTypingInPlaceWithoutSendingTheLocalSpelling()
    @Test fun backDismissesOnlyTheOfferAndNewTypingAfterApprovalCanRunAutomatically() =
        ime.backDismissesOnlyTheOfferAndNewTypingAfterApprovalCanRunAutomatically()
    @Test fun firstAiKeyWithOneSavedServiceProposesItsPresetWithoutAuthorizingChat() =
        ime.firstAiKeyWithOneSavedServiceProposesItsPresetWithoutAuthorizingChat()
    @Test fun aNewModelOrMultipleServicesRequireAnExplicitSetupChoice() =
        ime.aNewModelOrMultipleServicesRequireAnExplicitSetupChoice()
    @Test fun choosingTheFirstOfSeveralServicesLeadsToTypingWithoutGrantingIt() =
        ime.choosingTheFirstOfSeveralServicesLeadsToTypingWithoutGrantingIt()
    @Test fun customServiceWithoutAModelGoesStraightToTheModelPage() =
        ime.customServiceWithoutAModelGoesStraightToTheModelPage()
    @Test fun firstAiActivationStaysManualForATapOnlyProfile() = ime.firstAiActivationStaysManualForATapOnlyProfile()
    @Test fun aLongServiceReviewKeepsItsFullAddressAndBothActionsWithoutSending() =
        ime.aLongServiceReviewKeepsItsFullAddressAndBothActionsWithoutSending()
    @Test fun slidingOffTheModeKeyDoesNotOpenAnOfferOrSwitchSources() =
        ime.slidingOffTheModeKeyDoesNotOpenAnOfferOrSwitchSources()
    @Test fun changingTheTriggerUnderAHeldApprovalNeverEnablesTheNewProfile() =
        ime.changingTheTriggerUnderAHeldApprovalNeverEnablesTheNewProfile()
    @Test fun replacingTheServiceAndTriggerUnderAPressedConfirmationLeavesBothTasksOff() =
        ime.replacingTheServiceAndTriggerUnderAPressedConfirmationLeavesBothTasksOff()
    @Test fun aStaleTypingReviewCannotAuthorizeAReplacementOrFollowTheEditor() =
        ime.aStaleTypingReviewCannotAuthorizeAReplacementOrFollowTheEditor()
    @Test fun aiKeyWithoutAServiceKeepsTheEditorUntilSetupIsRequested() =
        ime.aiKeyWithoutAServiceKeepsTheEditorUntilSetupIsRequested()
    @Test fun localModeOpensTheControlPanelDirectlyWithoutPassingTheDraft() =
        ime.localModeOpensTheControlPanelDirectlyWithoutPassingTheDraft()
    @Test fun typingGearOpensOnlyTheAppTypingTabAndReadsItBackOnReturn() =
        ime.typingGearOpensOnlyTheAppTypingTabAndReadsItBackOnReturn()

    // ImeSmartSessionCases.kt
    @Test fun changingChatWhileTypingWaitsNeverReroutesOrResubmitsTheDraft() =
        ime.changingChatWhileTypingWaitsNeverReroutesOrResubmitsTheDraft()
    @Test fun replacingTypingWhileChatWaitsKeepsTheReplyAndProtectsTheOldDraft() =
        ime.replacingTypingWhileChatWaitsKeepsTheReplyAndProtectsTheOldDraft()
    @Test fun replacingTypingDuringARequestKeepsChatAndTheLiteralSpelling() =
        ime.replacingTypingDuringARequestKeepsChatAndTheLiteralSpelling()
    @Test fun aTypingGrantNeverOverridesPrivateOrConversionOnlyEditors() =
        ime.aTypingGrantNeverOverridesPrivateOrConversionOnlyEditors()
    @Test fun unusableRepliesRetainTheSpellingAndNeverTriggerAnotherCallOrLocalSelection() =
        ime.unusableRepliesRetainTheSpellingAndNeverTriggerAnotherCallOrLocalSelection()
    @Test fun emptySmartReplyOffersPinyinRepairOnlyAfterSwitchingToLocal() =
        ime.emptySmartReplyOffersPinyinRepairOnlyAfterSwitchingToLocal()
    @Test fun smartDeadlineKeepsLocalCandidatesAndNeverReplaysOrAppliesTheLateReply() =
        ime.smartDeadlineKeepsLocalCandidatesAndNeverReplaysOrAppliesTheLateReply()
    @Test fun slowSmartCallCannotFollowEditsOrMoveToANewField() = ime.slowSmartCallCannotFollowEditsOrMoveToANewField()
    @Test fun restartingKeepsAnAnswerOnlyWithAVerifiedSpellingAndTheCurrentProfile() =
        ime.restartingKeepsAnAnswerOnlyWithAVerifiedSpellingAndTheCurrentProfile()
    @Test fun rotatingRetainsVisibleChoicesWithoutPayingAgainOrAdoptingTheOldPress() =
        ime.rotatingRetainsVisibleChoicesWithoutPayingAgainOrAdoptingTheOldPress()
    @Test fun rotationHideAndTwoSourceChangesRetireThePendingAnswerButKeepRetry() =
        ime.rotationHideAndTwoSourceChangesRetireThePendingAnswerButKeepRetry()
    @Test fun hidingCannotReplayARequestOrReplaceTheVisibleAnswerWithALateReply() =
        ime.hidingCannotReplayARequestOrReplaceTheVisibleAnswerWithALateReply()
    @Test fun stoppingThenSwitchingSourcesNeverReplaysAndRetryBecomesReady() =
        ime.stoppingThenSwitchingSourcesNeverReplaysAndRetryBecomesReady()

    // ImeToolCases.kt
    @Test fun aToolLoadsOnlyItsOwnControlsAndReusesThemUntilRebuild() =
        ime.aToolLoadsOnlyItsOwnControlsAndReusesThemUntilRebuild()
    @Test fun retiredToolButtonsCannotOpenDrawersInTheNewKeyboard() =
        ime.retiredToolButtonsCannotOpenDrawersInTheNewKeyboard()
    @Test fun cancelledStrokeAndClearedRecognitionKeepTheTypedDraft() =
        ime.cancelledStrokeAndClearedRecognitionKeepTheTypedDraft()
    @Test fun removedHandwritingChipsCannotReplaceANewDraft() = ime.removedHandwritingChipsCannotReplaceANewDraft()
    @Test fun slidingOffThePictureOrTextActionKeepsTheStickerInReview() =
        ime.slidingOffThePictureOrTextActionKeepsTheStickerInReview()
    @Test fun stickersUseExplicitReviewAndTemporaryPngAccessOnlyInReceivingEditors() =
        ime.stickersUseExplicitReviewAndTemporaryPngAccessOnlyInReceivingEditors()
    @Test fun decliningAPictureLeavesTextOptionalAndCannotFollowTheNextEditor() =
        ime.decliningAPictureLeavesTextOptionalAndCannotFollowTheNextEditor()
    @Test fun onlyBundledPngNamesAreReadableAndEditorsMustAcceptPng() =
        ime.onlyBundledPngNamesAreReadableAndEditorsMustAcceptPng()
    @Test fun textOnlyStickerFallbackAndEmojiNeverOverwriteACompositionOrSendAChat() =
        ime.textOnlyStickerFallbackAndEmojiNeverOverwriteACompositionOrSendAChat()

    // ImeTypingCases.kt
    @Test fun keyboardStartupAndBurst() = ime.keyboardStartupAndBurst()
    @Test fun aDetachedAssistantBackspaceCannotDisarmTheEditorsPress() =
        ime.aDetachedAssistantBackspaceCannotDisarmTheEditorsPress()
    @Test fun sentenceCapsUsesTheEditorsInitialModeAndKeepsTheFirstTwoLetters() =
        ime.sentenceCapsUsesTheEditorsInitialModeAndKeepsTheFirstTwoLetters()
    @Test fun oneTapCanLowercaseTheStartOfASentenceWithoutLockingCaps() =
        ime.oneTapCanLowercaseTheStartOfASentenceWithoutLockingCaps()
    @Test fun aLateCaretEchoCannotSwallowTheOtherThumbsManualShift() =
        ime.aLateCaretEchoCannotSwallowTheOtherThumbsManualShift()
    @Test fun shiftFirstKeepsTheCapitalOnTheIntendedLetterInEitherReleaseOrder() =
        ime.shiftFirstKeepsTheCapitalOnTheIntendedLetterInEitherReleaseOrder()
    @Test fun holdingShiftWithTheOtherThumbDoesNotLatchOrUnlockCaps() =
        ime.holdingShiftWithTheOtherThumbDoesNotLatchOrUnlockCaps()
    @Test fun overlappingThumbsAndAnImmediateBackspaceFollowReleaseOrder() =
        ime.overlappingThumbsAndAnImmediateBackspaceFollowReleaseOrder()
    @Test fun aSecondThumbDisarmsASwipeEvenAfterItLifts() = ime.aSecondThumbDisarmsASwipeEvenAfterItLifts()
    @Test fun overlappingFingersKeepReleaseOrderAndTheOriginalPrefixInAllThreeLayouts() =
        ime.overlappingFingersKeepReleaseOrderAndTheOriginalPrefixInAllThreeLayouts()
    @Test fun riskyKeysRequireAReleaseOnTheSameKeyEvenWithBatchedMoves() =
        ime.riskyKeysRequireAReleaseOnTheSameKeyEvenWithBatchedMoves()

    // ImeVoiceCases.kt
    @Test fun homeShortcutsOpenOnlyTheRequestedToolAndNeverRecordTheLocalExercise() =
        ime.homeShortcutsOpenOnlyTheRequestedToolAndNeverRecordTheLocalExercise()
    @Test fun dictationNeedsOneMicTapAndAnExplicitUseForTheCurrentField() =
        ime.dictationNeedsOneMicTapAndAnExplicitUseForTheCurrentField()
    @Test fun dictationPreservesTheSpellingAndInsertsTheExactWordsOnce() =
        ime.dictationPreservesTheSpellingAndInsertsTheExactWordsOnce()
    @Test fun longDictationScrollsWithoutMovingTheActionsOrWritingEarly() =
        ime.longDictationScrollsWithoutMovingTheActionsOrWritingEarly()
    @Test fun movingTheCaretOrCancellingInvalidatesTheVoicePreview() =
        ime.movingTheCaretOrCancellingInvalidatesTheVoicePreview()
    @Test fun voiceWithoutPermissionLinksToTheActualSetupAndNeverRequestsOnOpen() =
        ime.voiceWithoutPermissionLinksToTheActualSetupAndNeverRequestsOnOpen()
    @Test fun spokenFollowUpsAreSingleShotEditableAndBoundToTheCurrentChat() =
        ime.spokenFollowUpsAreSingleShotEditableAndBoundToTheCurrentChat()
    @Test fun aLanguageMenuInterruptsVoiceAndAnotherFieldRetiresTheDelayedAnswer() =
        ime.aLanguageMenuInterruptsVoiceAndAnotherFieldRetiresTheDelayedAnswer()
    @Test fun slidingOffTheMicrophoneCannotBeginDictationOrDiscardItsPreview() =
        ime.slidingOffTheMicrophoneCannotBeginDictationOrDiscardItsPreview()
    @Test fun aFinalTranscriptWhileHoldingStopCannotStartAnotherRecording() =
        ime.aFinalTranscriptWhileHoldingStopCannotStartAnotherRecording()
    @Test fun aStopClickBeforeTheRetryLabelPaintsCannotBeginDictationAgain() =
        ime.aStopClickBeforeTheRetryLabelPaintsCannotBeginDictationAgain()
    @Test fun aHeldMicrophoneCannotStartListeningInAnotherEditor() =
        ime.aHeldMicrophoneCannotStartListeningInAnotherEditor()
    @Test fun openingLanguagesRetiresOnlyUnfinishedDictationAndKeepsAReadyPreview() =
        ime.openingLanguagesRetiresOnlyUnfinishedDictationAndKeepsAReadyPreview()

    // ImeWritingCases.kt
    @Test fun everydayToolsStayWithinThreeGesturesAndKeepTheSameEditor() =
        ime.everydayToolsStayWithinThreeGesturesAndKeepTheSameEditor()
    @Test fun writingUsesTheExistingPinyinWithoutTouchingTheHostAndCanReturnToQuickTyping() =
        ime.writingUsesTheExistingPinyinWithoutTouchingTheHostAndCanReturnToQuickTyping()
    @Test fun writingRunsOnlyOnTapAndAdoptsEachRoundLocallyUntilExplicitInsert() =
        ime.writingRunsOnlyOnTapAndAdoptsEachRoundLocallyUntilExplicitInsert()
    @Test fun writingSwitchRestoresBothRankedListsWithoutAnotherRequest() =
        ime.writingSwitchRestoresBothRankedListsWithoutAnotherRequest()
    @Test fun writingLimitKeepsEveryAdoptedRoundAndExplainsOversizedSuggestions() =
        ime.writingLimitKeepsEveryAdoptedRoundAndExplainsOversizedSuggestions()
    @Test fun writingSharesOnlyTheHighlightedPartAndTheChosenBranch() =
        ime.writingSharesOnlyTheHighlightedPartAndTheChosenBranch()
    @Test fun writingHighlightAndRequestSkipTheSameDividedAccent() =
        ime.writingHighlightAndRequestSkipTheSameDividedAccent()
    @Test fun writingHighlightAndUndoKeepTheWholeJoinedEmojiAcrossAFieldChange() =
        ime.writingHighlightAndUndoKeepTheWholeJoinedEmojiAcrossAFieldChange()
    @Test fun recentWritingAcrossANewlineOmitsTheWholeFlagInMixedDirectionText() =
        ime.recentWritingAcrossANewlineOmitsTheWholeFlagInMixedDirectionText()
    @Test fun backspaceAndUndoRespectWholeTextElementsInAnOwnedDraft() =
        ime.backspaceAndUndoRespectWholeTextElementsInAnOwnedDraft()
    @Test fun recentWorkspaceCutsRespectWholeEmojiOnThisAndroidVersion() =
        ime.recentWorkspaceCutsRespectWholeEmojiOnThisAndroidVersion()
    @Test fun changingScopeRetiresTheOldRequestAndNeverCarriesConsentAcrossGrants() =
        ime.changingScopeRetiresTheOldRequestAndNeverCarriesConsentAcrossGrants()
    @Test fun returningToAnUneditedDraftKeepsItsSeparatePaidPreview() =
        ime.returningToAnUneditedDraftKeepsItsSeparatePaidPreview()
    @Test fun writingSurvivesRotationOnlyInItsOwnEditorWithNoImplicitRequest() =
        ime.writingSurvivesRotationOnlyInItsOwnEditorWithNoImplicitRequest()
    @Test fun waitingWorkspaceCannotSendOrInsertIntoTheNextEditor() =
        ime.waitingWorkspaceCannotSendOrInsertIntoTheNextEditor()
}
