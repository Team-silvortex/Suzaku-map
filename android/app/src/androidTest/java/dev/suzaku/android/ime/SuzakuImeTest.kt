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
    @Test fun aReplacedLevelLeavesTheFirstGestureForTyping() =
        ime.aReplacedLevelLeavesTheFirstGestureForTyping()
    @Test fun aLevelConflictReportsTheActualLevelWhenReopened() =
        ime.aLevelConflictReportsTheActualLevelWhenReopened()
    @Test fun aLevelConflictDoesNotFollowTheWriterToAnotherField() =
        ime.aLevelConflictDoesNotFollowTheWriterToAnotherField()
    @Test fun readbackStopsCallingTheEarlierLevelCurrentAfterAnotherEdit() =
        ime.readbackStopsCallingTheEarlierLevelCurrentAfterAnotherEdit()
    @Test fun commandStripRetiresTheOldLevelWithoutMovingTheOtherChoices() =
        ime.commandStripRetiresTheOldLevelWithoutMovingTheOtherChoices()
    @Test fun aLevelChangeWithdrawsTheEarlierApplyActionWithoutLosingText() =
        ime.aLevelChangeWithdrawsTheEarlierApplyActionWithoutLosingText()
    @Test fun aReviewedLevelLeavesTheFirstGestureForTyping() =
        ime.aReviewedLevelLeavesTheFirstGestureForTyping()
    @Test fun typingDuringALevelSaveKeepsTheAssistantActionAndItsNamedResult() =
        ime.typingDuringALevelSaveKeepsTheAssistantActionAndItsNamedResult()
    @Test fun aNewFieldDoesNotInheritAPendingLevelNotice() =
        ime.aNewFieldDoesNotInheritAPendingLevelNotice()
    @Test fun aNewAssistantVisitRetiresAPendingLevelNotice() =
        ime.aNewAssistantVisitRetiresAPendingLevelNotice()
    @Test fun protectedSpellingInWriteKeepsLocalChoicesAcrossWords() =
        ime.protectedSpellingInWriteKeepsLocalChoicesAcrossWords()
    @Test fun protectedPullStartingJustBeforeLongPressOpensTheGrid() =
        ime.protectedPullStartingJustBeforeLongPressOpensTheGrid()
    @Test fun protectedPullStartingAtLongPressLeavesTheStripAlone() =
        ime.protectedPullStartingAtLongPressLeavesTheStripAlone()
    @Test fun aProtectedSpellingStillOpensOnTheFirstPull() =
        ime.aProtectedSpellingStillOpensOnTheFirstPull()
    @Test fun aReviewedKeyboardChangeLeavesTheFirstGestureForTyping() =
        ime.aReviewedKeyboardChangeLeavesTheFirstGestureForTyping()
    @Test fun theSavedCheckKeepsTheDraftAndDoesNotFollowTheAssistantOrAnotherField() =
        ime.theSavedCheckKeepsTheDraftAndDoesNotFollowTheAssistantOrAnotherField()
    @Test fun keyboardCommandsFromHandwritingReturnToUsableKeys() =
        ime.keyboardCommandsFromHandwritingReturnToUsableKeys()
    @Test fun returningFromSettingsDoesNotRestartOrAdoptAnUnfinishedResult() =
        ime.returningFromSettingsDoesNotRestartOrAdoptAnUnfinishedResult()
    @Test fun assistantKeepsReadySmartChoicesOnlyOnTheOriginalDraft() =
        ime.assistantKeepsReadySmartChoicesOnlyOnTheOriginalDraft()
    @Test fun commandsWithANumberRowKeepTheSpaceBarReachable() =
        ime.commandsWithANumberRowKeepTheSpaceBarReachable()
    @Test fun aDifferentHandwritingChoiceNeedsAFreshPressToInsert() =
        ime.aDifferentHandwritingChoiceNeedsAFreshPressToInsert()
    @Test fun anotherStrokeRetiresThePreviouslySelectedHandwritingWord() =
        ime.anotherStrokeRetiresThePreviouslySelectedHandwritingWord()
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

    // ImeCandidateGridCases.kt
    @Test fun candidateGridKeepsShortPullsInertAndAllowsADeliberateSlowDrag() =
        ime.candidateGridKeepsShortPullsInertAndAllowsADeliberateSlowDrag()
    @Test fun candidateGridSpansBothPagesAndKeepsTheKeyboardStill() =
        ime.candidateGridSpansBothPagesAndKeepsTheKeyboardStill()
    @Test fun candidateGridKeepsThePinyinRemainderAndUndo() =
        ime.candidateGridKeepsThePinyinRemainderAndUndo()
    @Test fun candidateGridTakesANewTapAtTheTopAfterDraggingBack() =
        ime.candidateGridTakesANewTapAtTheTopAfterDraggingBack()
    @Test fun candidateGridStopsAnActiveFlingBeforeChoosing() =
        ime.candidateGridStopsAnActiveFlingBeforeChoosing()
    @Test fun candidateGridFoldedBackStrokeNeverChoosesATile() =
        ime.candidateGridFoldedBackStrokeNeverChoosesATile()
    @Test fun candidateGridKeepsAMergedUpstrokeAndItsReturnOffTheWords() =
        ime.candidateGridKeepsAMergedUpstrokeAndItsReturnOffTheWords()
    @Test fun candidateGridUsesTheSameModelAnswerAndDisarmsHeldTiles() =
        ime.candidateGridUsesTheSameModelAnswerAndDisarmsHeldTiles()
    @Test fun candidateGridReviewsTheSelectedLongAnswerBeforeWriting() =
        ime.candidateGridReviewsTheSelectedLongAnswerBeforeWriting()
    @Test fun candidateGridRetiresOnRotationAndReopensBesideTheHandRail() =
        ime.candidateGridRetiresOnRotationAndReopensBesideTheHandRail()
    @Test fun candidateGridKeepsJapaneseRankAndScrollIsNotAChoice() =
        ime.candidateGridKeepsJapaneseRankAndScrollIsNotAChoice()
    @Test fun candidateGridReviewsAMixedSentenceBeyondTwoLines() =
        ime.candidateGridReviewsAMixedSentenceBeyondTwoLines()
    @Test fun hybridShowsLocalWordsWhileWaitingAndEnterKeepsItsOriginalChoice() =
        ime.hybridShowsLocalWordsWhileWaitingAndEnterKeepsItsOriginalChoice()
    @Test fun hybridPrefersOneModelLeadAndPreservesLocalStepsAndUndo() =
        ime.hybridPrefersOneModelLeadAndPreservesLocalStepsAndUndo()
    @Test fun hybridPinyinHandoffRestoresTheGridWithoutReplayingTheRequest() =
        ime.hybridPinyinHandoffRestoresTheGridWithoutReplayingTheRequest()
    @Test fun hybridPinyinHandoffAfterRotationSendsOnlyAnExplicitlyEditedTail() =
        ime.hybridPinyinHandoffAfterRotationSendsOnlyAnExplicitlyEditedTail()
    @Test fun hybridPinyinHandoffRejectsTheOldModelWhenTheSourceChangedWhileHidden() =
        ime.hybridPinyinHandoffRejectsTheOldModelWhenTheSourceChangedWhileHidden()
    @Test fun hybridLanguageRoundTripKeepsTheAcceptedWordsOffTheWire() =
        ime.hybridLanguageRoundTripKeepsTheAcceptedWordsOffTheWire()
    @Test fun hybridLanguageSwitchRejoinsAnEnglishEndingOnlyInTheKeyboard() =
        ime.hybridLanguageSwitchRejoinsAnEnglishEndingOnlyInTheKeyboard()
    @Test fun hybridStopWinsWhenAnAnswerArrivesUnderThePress() =
        ime.hybridStopWinsWhenAnAnswerArrivesUnderThePress()
    @Test fun aCancelledHybridStopLeavesTheAnswerAvailable() =
        ime.aCancelledHybridStopLeavesTheAnswerAvailable()
    @Test fun aiStopWinsWhenAnAnswerArrivesUnderThePress() =
        ime.aiStopWinsWhenAnAnswerArrivesUnderThePress()
    @Test fun slidingOffAiStopKeepsTheOriginalAnswer() =
        ime.slidingOffAiStopKeepsTheOriginalAnswer()
    @Test fun hybridStopDoesNotBecomeRetryOnTimeout() =
        ime.hybridStopDoesNotBecomeRetryOnTimeout()
    @Test fun aHybridStopClickBeforeRetryDrawCannotStartAnotherRequest() =
        ime.aHybridStopClickBeforeRetryDrawCannotStartAnotherRequest()
    @Test fun aHybridStopPressSpanningTheRetryDrawCannotStartAnotherRequest() =
        ime.aHybridStopPressSpanningTheRetryDrawCannotStartAnotherRequest()
    @Test fun aHybridStopPressBeforeTheAnswerIsPaintedCannotChooseIt() =
        ime.aHybridStopPressBeforeTheAnswerIsPaintedCannotChooseIt()
    @Test fun hybridPinyinStepCannotTakeAnUndisplayedAnswerIntoUndo() =
        ime.hybridPinyinStepCannotTakeAnUndisplayedAnswerIntoUndo()
    @Test fun hybridPinyinStepCanHideImmediatelyAndUndoAfterALateReply() =
        ime.hybridPinyinStepCanHideImmediatelyAndUndoAfterALateReply()
    @Test fun hybridPinyinStepInTheGridOnlyKeepsPreviouslyOfferedChoices() =
        ime.hybridPinyinStepInTheGridOnlyKeepsPreviouslyOfferedChoices()
    @Test fun hybridGridKeepsItsPageAndTapWhileTheModelAnswers() =
        ime.hybridGridKeepsItsPageAndTapWhileTheModelAnswers()
    @Test fun hybridRetryDoesNotHideLocalChoicesAndLongAnswersNeedReview() =
        ime.hybridRetryDoesNotHideLocalChoicesAndLongAnswersNeedReview()
    @Test fun hybridSourceChangesRetireTouchesAndDoNotSendTheDraftAgain() =
        ime.hybridSourceChangesRetireTouchesAndDoNotSendTheDraftAgain()
    @Test fun hybridApprovalDismissalKeepsTheCurrentLocalWordsAndGridUsable() =
        ime.hybridApprovalDismissalKeepsTheCurrentLocalWordsAndGridUsable()
    @Test fun hybridLocalTapStillWinsWhenTheSameWordArrivesUnderTheThumb() =
        ime.hybridLocalTapStillWinsWhenTheSameWordArrivesUnderTheThumb()
    @Test fun hybridEnterDoesNotChooseAScrolledAwayRankOrAnEditablePrefix() =
        ime.hybridEnterDoesNotChooseAScrolledAwayRankOrAnEditablePrefix()
    @Test fun hybridDoesNotReuseAnAnswerOrPressAcrossEditors() =
        ime.hybridDoesNotReuseAnAnswerOrPressAcrossEditors()
    @Test fun hybridKeepsBothLocalInitialReadingsWhenTheModelMisses() =
        ime.hybridKeepsBothLocalInitialReadingsWhenTheModelMisses()
    @Test fun hybridLongDuplicateComesBackAtTheStartAfterANarrowerLayout() =
        ime.hybridLongDuplicateComesBackAtTheStartAfterANarrowerLayout()
    @Test fun hybridLongDuplicateAfterAPauseDoesNotRepeatEitherRequestOnResize() =
        ime.hybridLongDuplicateAfterAPauseDoesNotRepeatEitherRequestOnResize()
    @Test fun hybridLongDuplicateKeepsAFullWordReachable() =
        ime.hybridLongDuplicateKeepsAFullWordReachable()
    @Test fun hybridRestoresTheLocalLeadAfterAnEditBackToTheSamePage() =
        ime.hybridRestoresTheLocalLeadAfterAnEditBackToTheSamePage()
    @Test fun hybridReplaysShortAndMisspelledReadingsWithoutExtraCalls() =
        ime.hybridReplaysShortAndMisspelledReadingsWithoutExtraCalls()
    @Test fun hybridReplaysJapaneseConversionAlternativesAndReview() =
        ime.hybridReplaysJapaneseConversionAlternativesAndReview()
    @Test fun hybridReplaysEnglishContinuationsAndWritesOnlyAfterReview() =
        ime.hybridReplaysEnglishContinuationsAndWritesOnlyAfterReview()

    // ImeCandidateCases.kt
    @Test fun pullingASingleModelWordDoesNotChooseIt() =
        ime.pullingASingleModelWordDoesNotChooseIt()
    @Test fun pinyinStepsKeepOneSpanAndBackspaceReversesEachChoice() =
        ime.pinyinStepsKeepOneSpanAndBackspaceReversesEachChoice()
    @Test fun localPinyinHandoffKeepsTheNextStepAndUndoesInOrder() =
        ime.localPinyinHandoffKeepsTheNextStepAndUndoesInOrder()
    @Test fun modelPinyinHandoffOnRestartKeepsThePrefixAndManualBoundary() =
        ime.modelPinyinHandoffOnRestartKeepsThePrefixAndManualBoundary()
    @Test fun pinyinStepsReuseOneModelAnswerAndKeepEveryRankReachable() =
        ime.pinyinStepsReuseOneModelAnswerAndKeepEveryRankReachable()
    @Test fun pinyinStepsDoNotFollowAChangedDraftOrAnotherField() =
        ime.pinyinStepsDoNotFollowAChangedDraftOrAnotherField()
    @Test fun pinyinStepsRetainTheUnfinishedLastSyllableOnALiteralOnlyLocalPage() =
        ime.pinyinStepsRetainTheUnfinishedLastSyllableOnALiteralOnlyLocalPage()
    @Test fun pinyinStepsDisarmHeldEnterAndOnlyTheEditedTailCanStartANewRequest() =
        ime.pinyinStepsDisarmHeldEnterAndOnlyTheEditedTailCanStartANewRequest()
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
    @Test fun windowPullReachesALaterWordWithoutChangingPages() =
        ime.windowPullReachesALaterWordWithoutChangingPages()
    @Test fun windowTouchesCanHideTapTheFieldAndContinueTheSecondPage() =
        ime.windowTouchesCanHideTapTheFieldAndContinueTheSecondPage()
    @Test fun aTapOnTheDownArrowHidesWithoutFolding() = ime.aTapOnTheDownArrowHidesWithoutFolding()
    @Test fun hidingInTheFirstTypingBurstRetainsTheVerifiedReading() =
        ime.hidingInTheFirstTypingBurstRetainsTheVerifiedReading()
    @Test fun identicalFieldsCannotBorrowTheAnswerAndADeclinedAnchorKeepsTheText() =
        ime.identicalFieldsCannotBorrowTheAnswerAndADeclinedAnchorKeepsTheText()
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
    @Test fun aBatchedCloseCannotCancelTheLetterTypedBeforeAnchorConfirmation() =
        ime.aBatchedCloseCannotCancelTheLetterTypedBeforeAnchorConfirmation()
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
    @Test fun releasingAnOldWordAfterTheNewPromptIsReadyStillNeedsAFreshTap() =
        ime.releasingAnOldWordAfterTheNewPromptIsReadyStillNeedsAFreshTap()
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
    @Test fun aSpanClosedBeforeRotationRechecksTheOriginalSpelling() =
        ime.aSpanClosedBeforeRotationRechecksTheOriginalSpelling()
    @Test fun aSpanClosedAfterRotationRechecksTheOriginalSpelling() =
        ime.aSpanClosedAfterRotationRechecksTheOriginalSpelling()
    @Test fun aSecondRebuildKeepsThePendingSpellingCheck() =
        ime.aSecondRebuildKeepsThePendingSpellingCheck()
    @Test fun aNewRangeRetiresTheRotationDraftEvenAtTheSameCaret() =
        ime.aNewRangeRetiresTheRotationDraftEvenAtTheSameCaret()
    @Test fun aShorterRangeDuringRotationCannotRecoverTheLongerSpelling() =
        ime.aShorterRangeDuringRotationCannotRecoverTheLongerSpelling()
    @Test fun aShorterLiveSpanCannotDuplicateTheSpellingOnTheNextKey() =
        ime.aShorterLiveSpanCannotDuplicateTheSpellingOnTheNextKey()
    @Test fun aWiderLiveSpanCannotReplaceAcceptedTextOnRelease() =
        ime.aWiderLiveSpanCannotReplaceAcceptedTextOnRelease()
    @Test fun aFreshSpellingCanEndAtTheSameCaretAfterAChoice() =
        ime.aFreshSpellingCanEndAtTheSameCaretAfterAChoice()
    @Test fun anEarlyCloseCannotTransferTheSameSpellingToAnotherField() =
        ime.anEarlyCloseCannotTransferTheSameSpellingToAnotherField()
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
    @Test fun aNumberInALiveSpellingDoesNotPromiseAPrivateWord() =
        ime.aNumberInALiveSpellingDoesNotPromiseAPrivateWord()
    @Test fun hybridKeepsItsModeAndSourceKeyWhileWaitingForLetters() =
        ime.hybridKeepsItsModeAndSourceKeyWhileWaitingForLetters()
    @Test fun pausingWithADigitKeepsTheSameWordManualWhenLettersArrive() =
        ime.pausingWithADigitKeepsTheSameWordManualWhenLettersArrive()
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
    @Test fun aHandwritingWordPickedAtTheEdgeStaysReadableAfterCancellingAStroke() =
        ime.aHandwritingWordPickedAtTheEdgeStaysReadableAfterCancellingAStroke()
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
    @Test fun aShortPullCannotChooseAWordInPlaceOfTheVoicePreview() =
        ime.aShortPullCannotChooseAWordInPlaceOfTheVoicePreview()
    @Test fun browsingWordsDuringDictationKeepsThePreviewUntilCancel() =
        ime.browsingWordsDuringDictationKeepsThePreviewUntilCancel()
    @Test fun choosingAWordRetiresAHeldVoiceAppend() = ime.choosingAWordRetiresAHeldVoiceAppend()
    @Test fun aQueuedInsertCannotOutliveAnEditToTheVoicePreview() =
        ime.aQueuedInsertCannotOutliveAnEditToTheVoicePreview()
    @Test fun longDictationInLandscapeLeavesTheOriginalLineVisibleAndEditable() =
        ime.longDictationInLandscapeLeavesTheOriginalLineVisibleAndEditable()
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

    // ImeWriteBackCases.kt
    @Test fun writingSelectionWarnsBeforeReplacingOnlyTheSelectedWords() =
        ime.writingSelectionWarnsBeforeReplacingOnlyTheSelectedWords()
    @Test fun inlineTypingAfterARefusedLocalWordKeepsTheOriginalSpelling() =
        ime.inlineTypingAfterARefusedLocalWordKeepsTheOriginalSpelling()
    @Test fun inlineTypingAfterARefusedModelWordKeepsTheOriginalSpelling() =
        ime.inlineTypingAfterARefusedModelWordKeepsTheOriginalSpelling()
    @Test fun typingAfterAnUnreportedWriteLeavesTheOriginalSpellingInPlace() =
        ime.typingAfterAnUnreportedWriteLeavesTheOriginalSpellingInPlace()
    @Test fun writingEchoDuringRetryIsNotAnotherReview() =
        ime.writingEchoDuringRetryIsNotAnotherReview()
    @Test fun writingCheckLeavesTheNextFieldFreeToScroll() =
        ime.writingCheckLeavesTheNextFieldFreeToScroll()
    @Test fun writingCheckNeedsANewTapAndNeverFollowsTheNextEditor() =
        ime.writingCheckNeedsANewTapAndNeverFollowsTheNextEditor()
    @Test fun returningToTypingFromCheckClosesOnlyTheUnacceptedSpelling() =
        ime.returningToTypingFromCheckClosesOnlyTheUnacceptedSpelling()
    @Test fun writingEchoCannotIdentifyTwoDifferentEqualLengthRevisions() =
        ime.writingEchoCannotIdentifyTwoDifferentEqualLengthRevisions()
    @Test fun writingEchoCannotCoverACaretBetweenTwoExplicitInserts() =
        ime.writingEchoCannotCoverACaretBetweenTwoExplicitInserts()
    @Test fun writingEchoSplitRetryKeepsTheReopenedRevision() =
        ime.writingEchoSplitRetryKeepsTheReopenedRevision()
    @Test fun writingEchoDisarmsReinsertBeforeTheThumbLifts() =
        ime.writingEchoDisarmsReinsertBeforeTheThumbLifts()
    @Test fun writingEchoMovesTheNextExplicitWriteToTheReportedCaret() =
        ime.writingEchoMovesTheNextExplicitWriteToTheReportedCaret()
    @Test fun writingEchoKeepsTheLaterRejectedRevision() =
        ime.writingEchoKeepsTheLaterRejectedRevision()
    @Test fun writingEchoCanCoverTwoExplicitInsertsInOneBatch() =
        ime.writingEchoCanCoverTwoExplicitInsertsInOneBatch()
    @Test fun aDelayedInsertionReportKeepsTheLaterChangesInWrite() =
        ime.aDelayedInsertionReportKeepsTheLaterChangesInWrite()
    @Test fun writingReportKeepsTheNextEditAfterReplacingASelection() =
        ime.writingReportKeepsTheNextEditAfterReplacingASelection()
    @Test fun writingReportKeepsTheNextEditAfterReplacingAReversedSelection() =
        ime.writingReportKeepsTheNextEditAfterReplacingAReversedSelection()
    @Test fun writingReportForTheOriginalSpellingDoesNotThrowAwayTheRevision() =
        ime.writingReportForTheOriginalSpellingDoesNotThrowAwayTheRevision()
    @Test fun writingReportForTheOriginalSpellingCannotConfirmARefusedWrite() =
        ime.writingReportForTheOriginalSpellingCannotConfirmARefusedWrite()
    @Test fun writingReportCanCoalesceTheFirstSpellingWithItsReplacement() =
        ime.writingReportCanCoalesceTheFirstSpellingWithItsReplacement()
    @Test fun writingReportCannotAbsorbAChangedPositionInTheSpelling() =
        ime.writingReportCannotAbsorbAChangedPositionInTheSpelling()
    @Test fun writingReportForAnExplicitRetryStartsAtTheOriginalSpelling() =
        ime.writingReportForAnExplicitRetryStartsAtTheOriginalSpelling()
    @Test fun writingRetainsTheReviewedDraftWhenTheEditorRejectsReplacement() =
        ime.writingRetainsTheReviewedDraftWhenTheEditorRejectsReplacement()
    @Test fun aLateWriteReportRetiresOnlyTheCheckAndNeverInsertsTwice() =
        ime.aLateWriteReportRetiresOnlyTheCheckAndNeverInsertsTwice()

    // ImeWritingCases.kt
    @Test fun everydayToolsStayWithinThreeGesturesAndKeepTheSameEditor() =
        ime.everydayToolsStayWithinThreeGesturesAndKeepTheSameEditor()
    @Test fun writingPressCannotInsertAnEditByTheOtherThumb() =
        ime.writingPressCannotInsertAnEditByTheOtherThumb()
    @Test fun writingPressRetiresEvenWhenTheTextReturnsToItsOriginalValue() =
        ime.writingPressRetiresEvenWhenTheTextReturnsToItsOriginalValue()
    @Test fun writingPressCannotUndoOrClearANewerDraft() =
        ime.writingPressCannotUndoOrClearANewerDraft()

    @Test fun writingKeepsTheLocalPinyinChoiceAndQuickUndo() =
        ime.writingKeepsTheLocalPinyinChoiceAndQuickUndo()
    @Test fun writingKeepsTheHybridPinyinChoiceDuringAnExplicitConversion() =
        ime.writingKeepsTheHybridPinyinChoiceDuringAnExplicitConversion()
    @Test fun writingUsesTheExistingPinyinWithoutTouchingTheHostAndCanReturnToQuickTyping() =
        ime.writingUsesTheExistingPinyinWithoutTouchingTheHostAndCanReturnToQuickTyping()
    @Test fun writingGoalKeepsTheNewDateThroughAnotherRoundAndUndo() =
        ime.writingGoalKeepsTheNewDateThroughAnotherRoundAndUndo()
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
