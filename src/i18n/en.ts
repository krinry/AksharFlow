export interface Dictionary {
  appName: string;
  tagline: string;
  nav: {
    jungle: string;
    adaptive: string;
    exam: string;
    analytics: string;
  };
  layouts: {
    en_qwerty: string;
    hi_inscript: string;
    hi_remington_gail: string;
  };
  metrics: {
    wpm: string;
    netWpm: string;
    grossWpm: string;
    kph: string;
    accuracy: string;
    realAccuracy: string;
    finalAccuracy: string;
    errorRate: string;
    consistency: string;
    errors: string;
    line: string;
    time: string;
  };
  typing: {
    focusPrompt: string;
    capsLockOn: string;
    capsLockHindiHint: string;
    pendingShortI: string;
    restart: string;
    restartShortcut: string;
    zenMode: string;
    exitZen: string;
    touchModeHint: string;
    nextKey: string;
    withShift: string;
    withAltGr: string;
    weakDrillActive: string;
    exitDrill: string;
    restartLesson: string;
  };
  adaptive: {
    unlockedKeys: string;
    weakFocus: string;
    keyUnlockedTitle: string;
    confidenceLabel: string;
    heatmap: string;
    subModes: {
      flow_words: string;
      reflex_pseudo: string;
      bigram_sniper: string;
      exam_rhythm: string;
    };
    subModeHints: {
      flow_words: string;
      reflex_pseudo: string;
      bigram_sniper: string;
      exam_rhythm: string;
    };
    startingLevel: string;
    startingLevels: {
      beginner: string;
      intermediate: string;
      exam_speed: string;
    };
  };
  exam: {
    title: string;
    duration: string;
    minutes: string;
    passage: string;
    allowBackspace: string;
    strictMode: string;
    startExam: string;
    submitExam: string;
    waitingStart: string;
    remaining: string;
    addCustom: string;
    customTitle: string;
    customText: string;
    savePassage: string;
    cancel: string;
    reportTitle: string;
    retryExam: string;
    backToPractice: string;
    keystrokes: string;
    linesDone: string;
  };
  analytics: {
    title: string;
    totalSessions: string;
    avgNetWpm: string;
    bestNetWpm: string;
    avgAccuracy: string;
    trendTitle: string;
    weakKeysTitle: string;
    weakBigramsTitle: string;
    practiceWeakBigrams: string;
    practiceWeakKeys: string;
    historyTitle: string;
    mode: string;
    date: string;
    noData: string;
    noWeakData: string;
    attempts: string;
    jungleProgressTitle: string;
    starsEarned: string;
    lessonsCompleted: string;
  };
  settings: {
    title: string;
    close: string;
    targetWpm: string;
    targetAccuracy: string;
    unlockThreshold: string;
    volume: string;
    startingLevel: string;
    lessonLength: string;
    lessonLengths: {
      quick_revision: string;
      standard: string;
      intensive: string;
    };
    progressionMode: string;
    progressionModes: {
      recommended: string;
      strict_mastery: string;
    };
    crossModeLearning: string;
    crossModeLearningHint: string;
    backupTitle: string;
    exportJson: string;
    importMerge: string;
    importReplace: string;
    resetLayout: string;
    confirmReset: string;
    exportSuccess: string;
    importSuccess: string;
    resetSuccess: string;
  };
  sound: {
    label: string;
    off: string;
    blue: string;
    brown: string;
    red: string;
    thock: string;
  };
  fingers: {
    left_pinky: string;
    left_ring: string;
    left_middle: string;
    left_index: string;
    thumb: string;
    right_index: string;
    right_middle: string;
    right_ring: string;
    right_pinky: string;
    guideTitle: string;
    shiftPinky: string;
  };
  theme: {
    light: string;
    dark: string;
  };
  jungle: {
    title: string;
    subtitle: string;
    allStages: string;
    stages: {
      home_row: string;
      top_row_and_matras: string;
      bottom_row_and_conjuncts: string;
      shift_numbers_and_symbols: string;
      fluency_and_stories: string;
    };
    kinds: {
      key_intro: string;
      drill: string;
      words: string;
      sentences: string;
      review_challenge: string;
      mini_game: string;
    };
    unitLabel: string;
    lessonLabel: string;
    starsLabel: string;
    unlocked: string;
    locked: string;
    lockedHint: string;
    jumpWarningTitle: string;
    jumpWarningBody: string;
    jumpWarningConfirm: string;
    jumpWarningCancel: string;
    anyLessonNote: string;
    strictLockedNote: string;
    strictLockedToast: string;
    retryFocusedDrill: string;
    stageLabel: string;
    continueNext: string;
    backToMap: string;
    focusKeys: string;
    targetGoal: string;
    attemptsLabel: string;
    loading: string;
    loadError: string;
    retryLoad: string;
    emptyUnits: string;
    completeTitle: string;
    passedBadge: string;
    needThreeStars: string;
    newBest: string;
    yourResult: string;
    targetLabel: string;
    retry: string;
    nextLesson: string;
    game: {
      title: string;
      instructions: string;
      score: string;
      lives: string;
      popped: string;
      missed: string;
      activeTarget: string;
      typingBuffer: string;
      pause: string;
      resume: string;
      restart: string;
      switchHint: string;
      calmMotionNote: string;
      finishWave: string;
    };
  };
}

export const en: Dictionary = {
  appName: "AksharFlow",
  tagline: "Offline-First Adaptive Typing Studio",
  nav: {
    jungle: "Jungle Journey",
    adaptive: "Smart Adaptive",
    exam: "Exam Mode",
    analytics: "Analytics",
  },
  layouts: {
    en_qwerty: "English · QWERTY",
    hi_inscript: "Hindi · InScript",
    hi_remington_gail: "Hindi · Remington GAIL",
  },
  metrics: {
    wpm: "WPM",
    netWpm: "Net WPM",
    grossWpm: "Gross",
    kph: "CPCT KPH",
    accuracy: "Accuracy",
    realAccuracy: "Real Acc",
    finalAccuracy: "Final Acc",
    errorRate: "Error %",
    consistency: "Consistency",
    errors: "Errors",
    line: "Line",
    time: "Time",
  },
  typing: {
    focusPrompt: "Click here or start typing to begin",
    capsLockOn: "CapsLock ON",
    capsLockHindiHint: "Ignored in Hindi layouts",
    pendingShortI: "Pending ि",
    restart: "New Line",
    restartShortcut: "Tab + Enter",
    zenMode: "Zen Focus",
    exitZen: "Exit Zen",
    touchModeHint: "Tap any key below to type",
    nextKey: "Next",
    withShift: "Shift",
    withAltGr: "AltGr",
    weakDrillActive: "Weak-Key Drill",
    exitDrill: "Return to Adaptive",
    restartLesson: "Restart Lesson",
  },
  adaptive: {
    unlockedKeys: "Unlocked",
    weakFocus: "Focus",
    keyUnlockedTitle: "New Key Unlocked",
    confidenceLabel: "Confidence",
    heatmap: "Heatmap",
    subModes: {
      flow_words: "Flow Words",
      reflex_pseudo: "Pseudo-Words",
      bigram_sniper: "Bigram Sniper",
      exam_rhythm: "Exam Rhythm",
    },
    subModeHints: {
      flow_words: "3,800+ real words weighted toward weak keys",
      reflex_pseudo: "Pronounceable Markov pseudo-words for pure finger reflex",
      bigram_sniper: "Drill your slowest 2-key transitions",
      exam_rhythm: "Capitals, punctuation & numbers (15+ keys)",
    },
    startingLevel: "Starting Level",
    startingLevels: {
      beginner: "Beginner (Home Row)",
      intermediate: "Intermediate (Core Alpha)",
      exam_speed: "Exam Speed (All Keys)",
    },
  },
  exam: {
    title: "CPCT / SSC Timed Exam",
    duration: "Duration",
    minutes: "min",
    passage: "Passage",
    allowBackspace: "Backspace Allowed",
    strictMode: "Strict Exam (No Backspace)",
    startExam: "Load / Reset Exam",
    submitExam: "Finish & Score",
    waitingStart: "Timer starts on first keystroke",
    remaining: "Remaining",
    addCustom: "Add Custom Text",
    customTitle: "Passage Title",
    customText: "Paste practice paragraph...",
    savePassage: "Save Passage",
    cancel: "Cancel",
    reportTitle: "Exam Scorecard",
    retryExam: "Retry Passage",
    backToPractice: "Back to Smart Adaptive",
    keystrokes: "Keystrokes",
    linesDone: "Chunks Done",
  },
  analytics: {
    title: "Performance & Telemetry",
    totalSessions: "Sessions",
    avgNetWpm: "Avg Net WPM",
    bestNetWpm: "Best WPM",
    avgAccuracy: "Avg Accuracy",
    trendTitle: "WPM & Accuracy Trend",
    weakKeysTitle: "Top 5 Weakest Keys",
    weakBigramsTitle: "Slowest 2-Key Transitions",
    practiceWeakBigrams: "Drill Bigrams",
    practiceWeakKeys: "Practice Weak Keys",
    historyTitle: "Recent Session History",
    mode: "Mode",
    date: "Recorded",
    noData: "Complete a line or exam session to view your WPM trend.",
    noWeakData: "Type a few words first to rank your slowest or error-prone keys.",
    attempts: "hits",
    jungleProgressTitle: "Jungle Journey Mastery",
    starsEarned: "Stars Earned",
    lessonsCompleted: "Lessons Cleared",
  },
  settings: {
    title: "Adaptive Engine & Backup",
    close: "Close",
    targetWpm: "Target Speed (WPM)",
    targetAccuracy: "Min Accuracy (%)",
    unlockThreshold: "Unlock Confidence (%)",
    volume: "Audio Volume",
    startingLevel: "Adaptive Starting Level",
    lessonLength: "Jungle Lesson Length",
    lessonLengths: {
      quick_revision: "Quick (0.6×)",
      standard: "Standard (1.0×)",
      intensive: "Intensive (1.5×)",
    },
    progressionMode: "Jungle Progression Mode",
    progressionModes: {
      recommended: "Recommended (Jump Warning)",
      strict_mastery: "Strict Mastery (Locked)",
    },
    crossModeLearning: "Cross-Mode Weak-Key Radar",
    crossModeLearningHint: "Feed Jungle & Exam errors into weak-key radar without unlocking Adaptive keys.",
    backupTitle: "Local Backup & Progress (.json)",
    exportJson: "Export Progress (.json)",
    importMerge: "Import & Merge",
    importReplace: "Import & Replace",
    resetLayout: "Reset Current Layout",
    confirmReset: "Click again to confirm reset",
    exportSuccess: "Backup exported successfully.",
    importSuccess: "Backup restored into local database.",
    resetSuccess: "Layout progress reset to Home Row.",
  },
  sound: {
    label: "Switch Audio",
    off: "Muted",
    blue: "Clicky Blue",
    brown: "Tactile Brown",
    red: "Linear Red",
    thock: "Deep Thock",
  },
  fingers: {
    left_pinky: "Left Pinky",
    left_ring: "Left Ring",
    left_middle: "Left Middle",
    left_index: "Left Index",
    thumb: "Thumb",
    right_index: "Right Index",
    right_middle: "Right Middle",
    right_ring: "Right Ring",
    right_pinky: "Right Pinky",
    guideTitle: "Finger Guide",
    shiftPinky: "+ Pinky (Shift)",
  },
  theme: {
    light: "Light",
    dark: "Dark",
  },
  jungle: {
    title: "Jungle Journey",
    subtitle: "800 structured lessons across 32 progressive units",
    allStages: "All 32 Units",
    stages: {
      home_row: "Home Row (1-4)",
      top_row_and_matras: "Top Row & Matras (5-10)",
      bottom_row_and_conjuncts: "Bottom & Conjuncts (11-16)",
      shift_numbers_and_symbols: "Shift & Numbers (17-22)",
      fluency_and_stories: "Fluency, Patterns & Speed (23-32)",
    },
    kinds: {
      key_intro: "Key Intro",
      drill: "Rhythm Drill",
      words: "Word Builder",
      sentences: "Sentences",
      review_challenge: "Unit Boss",
      mini_game: "Balloon Game",
    },
    unitLabel: "Unit",
    lessonLabel: "Lesson",
    starsLabel: "Stars",
    unlocked: "Unlocked",
    locked: "Recommended Later",
    lockedHint: "Click to open now (earlier lessons recommended first).",
    jumpWarningTitle: "Jump Ahead Warning",
    jumpWarningBody: "We recommend completing previous lessons first for the best muscle memory and accuracy. Are you sure you want to open this lesson now?",
    jumpWarningConfirm: "Yes, Open Lesson",
    jumpWarningCancel: "Cancel",
    anyLessonNote: "All 800 lessons are open — jump ahead anytime with a quick reminder.",
    strictLockedNote: "Strict Mastery mode active — clear the previous lesson with 3+ stars to unlock.",
    strictLockedToast: "Pass the previous lesson with 3+ stars to unlock this node.",
    retryFocusedDrill: "Retry Focused Drill",
    stageLabel: "Stage",
    continueNext: "Continue Next",
    backToMap: "Back to Map",
    focusKeys: "Focus Keys",
    targetGoal: "Target",
    attemptsLabel: "Attempts",
    loading: "Loading 800-lesson curriculum...",
    loadError: "Could not load curriculum roadmap.",
    retryLoad: "Retry",
    emptyUnits: "No units match this stage filter.",
    completeTitle: "Lesson Complete",
    passedBadge: "Next lesson unlocked",
    needThreeStars: "Reach 3 stars (75%+ accuracy and steady speed) to unlock the next lesson.",
    newBest: "New personal best",
    yourResult: "Your Score",
    targetLabel: "Target",
    retry: "Retry Lesson",
    nextLesson: "Next Lesson",
    game: {
      title: "Balloon Pop Wave",
      instructions: "Type falling words before they pass the jungle floor. Every keystroke uses your active layout engine.",
      score: "Score",
      lives: "Lives",
      popped: "Popped",
      missed: "Missed",
      activeTarget: "Locked Target",
      typingBuffer: "Input Buffer",
      pause: "Pause",
      resume: "Resume",
      restart: "Restart Wave",
      switchHint: "Press Esc to unlock target, Space to flush short-i in Remington",
      calmMotionNote: "Calm motion enabled",
      finishWave: "Finish & Score",
    },
  },
};
