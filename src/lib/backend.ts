import { open as openFileDialog, save as saveFileDialog } from "@tauri-apps/plugin-dialog";
import {
  commands,
  type AnalyticsSnapshot_Serialize,
  type AppSettings,
  type BootstrapSnapshot_Serialize,
  type CustomPassage,
  type ExamPassage_Serialize,
  type GameKeyResult_Serialize,
  type JungleRoadmapSnapshot,
  type KeyEventDelta_Serialize,
  type KeyInputEvent,
  type KeycapDescriptor_Serialize,
  type LayoutKind,
  type LessonCompletionResult_Serialize,
  type SessionSnapshot_Serialize,
  type SessionSummary,
  type StartingLevel,
} from "@/lib/bindings";

const WEB_STORAGE_KEY = "aksharflow_backup_v1";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

type WasmEngineInstance = {
  get_bootstrap_state: (words_per_line?: number | null) => string;
  start_session: (layout: string, words_per_line?: number | null) => string;
  start_weak_key_drill: (
    layout: string,
    focus_key_ids_json: string,
    words_per_line?: number | null,
  ) => string;
  start_exam_session: (
    layout: string,
    passage_content: string,
    duration_secs: number,
    allow_backspace: boolean,
  ) => string;
  get_jungle_roadmap: (layout: string) => string;
  start_jungle_lesson: (layout: string, lesson_id: string) => string;
  complete_jungle_lesson: (
    net_wpm?: number | null,
    accuracy?: number | null,
    errors?: number | null,
    keystrokes?: number | null,
  ) => string;
  resolve_game_keystroke: (event_json: string, candidate_words_json: string) => string;
  process_key_event: (event_json: string) => string;
  finish_session: () => string;
  get_analytics: (layout: string) => string;
  update_settings: (settings_json: string) => string;
  export_backup_json: () => string;
  import_backup_json: (raw_json: string, replace: boolean) => string;
  reset_layout_progress: (layout: string) => string;
  apply_starting_level: (layout: string, level: string) => string;
  list_exam_passages: () => string;
  save_custom_passage: (title: string, language: string, content: string) => string;
  list_custom_passages: () => string;
  get_layout_keycaps: (layout: string) => string;
};

let wasmEnginePromise: Promise<WasmEngineInstance> | null = null;

function readWebBackup(): string | null {
  try {
    return typeof window !== "undefined" ? window.localStorage.getItem(WEB_STORAGE_KEY) : null;
  } catch {
    return null;
  }
}

function persistWebBackup(engine: WasmEngineInstance): void {
  try {
    if (typeof window !== "undefined") {
      window.localStorage.setItem(WEB_STORAGE_KEY, engine.export_backup_json());
    }
  } catch {
    // Ignore storage quota / private-mode restrictions.
  }
}

async function getWasmEngine(): Promise<WasmEngineInstance> {
  if (!wasmEnginePromise) {
    wasmEnginePromise = (async () => {
      const mod = await import("@/wasm-pkg/aksharflow_wasm.js");
      await mod.default();
      return new mod.WasmEngine(readWebBackup()) as unknown as WasmEngineInstance;
    })().catch((err) => {
      wasmEnginePromise = null;
      throw err;
    });
  }
  return wasmEnginePromise;
}

function parseJson<T>(raw: string): T {
  return JSON.parse(raw) as T;
}

function downloadJsonFile(filename: string, contents: string): void {
  const blob = new Blob([contents], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(url);
}

function pickJsonFileText(): Promise<string | null> {
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = ".json,application/json";
    input.style.display = "none";

    let settled = false;
    const finish = (value: string | null) => {
      if (settled) return;
      settled = true;
      input.remove();
      resolve(value);
    };

    input.addEventListener("change", () => {
      const file = input.files?.[0];
      if (!file) {
        finish(null);
        return;
      }
      void file.text().then(finish, () => finish(null));
    });
    input.addEventListener("cancel", () => finish(null));
    document.body.appendChild(input);
    input.click();
  });
}

/**
 * Dual-runtime backend adapter:
 * - On Tauri desktop, forwards calls straight to `tauri-specta` IPC (`commands.*`).
 * - On standard web browsers, lazily loads `aksharflow-wasm` backed by `localStorage`.
 */
export const backend = {
  async getBootstrapState(wordsPerLine: number | null): Promise<BootstrapSnapshot_Serialize> {
    if (isTauriRuntime()) return commands.getBootstrapState(wordsPerLine);
    const engine = await getWasmEngine();
    return parseJson<BootstrapSnapshot_Serialize>(engine.get_bootstrap_state(wordsPerLine));
  },

  async startSession(
    layout: LayoutKind,
    wordsPerLine: number | null,
  ): Promise<BootstrapSnapshot_Serialize> {
    if (isTauriRuntime()) return commands.startSession(layout, wordsPerLine);
    const engine = await getWasmEngine();
    return parseJson<BootstrapSnapshot_Serialize>(engine.start_session(layout, wordsPerLine));
  },

  async startWeakKeyDrill(
    layout: LayoutKind,
    focusKeyIds: string[],
    wordsPerLine: number | null,
  ): Promise<BootstrapSnapshot_Serialize> {
    if (isTauriRuntime()) return commands.startWeakKeyDrill(layout, focusKeyIds, wordsPerLine);
    const engine = await getWasmEngine();
    return parseJson<BootstrapSnapshot_Serialize>(
      engine.start_weak_key_drill(layout, JSON.stringify(focusKeyIds), wordsPerLine),
    );
  },

  async startExamSession(
    layout: LayoutKind,
    passageContent: string,
    durationSecs: number,
    allowBackspace: boolean,
  ): Promise<SessionSnapshot_Serialize> {
    if (isTauriRuntime()) {
      return commands.startExamSession(layout, passageContent, durationSecs, allowBackspace);
    }
    const engine = await getWasmEngine();
    return parseJson<SessionSnapshot_Serialize>(
      engine.start_exam_session(layout, passageContent, durationSecs, allowBackspace),
    );
  },

  async getJungleRoadmap(layout: LayoutKind): Promise<JungleRoadmapSnapshot> {
    if (isTauriRuntime()) return commands.getJungleRoadmap(layout);
    const engine = await getWasmEngine();
    return parseJson<JungleRoadmapSnapshot>(engine.get_jungle_roadmap(layout));
  },

  async startJungleLesson(
    layout: LayoutKind,
    lessonId: string,
  ): Promise<SessionSnapshot_Serialize> {
    if (isTauriRuntime()) return commands.startJungleLesson(layout, lessonId);
    const engine = await getWasmEngine();
    return parseJson<SessionSnapshot_Serialize>(engine.start_jungle_lesson(layout, lessonId));
  },

  async completeJungleLesson(
    netWpm: number | null,
    accuracy: number | null,
    errors: number | null,
    keystrokes: number | null,
  ): Promise<LessonCompletionResult_Serialize> {
    if (isTauriRuntime()) {
      return commands.completeJungleLesson(netWpm, accuracy, errors, keystrokes);
    }
    const engine = await getWasmEngine();
    const res = parseJson<LessonCompletionResult_Serialize>(
      engine.complete_jungle_lesson(netWpm, accuracy, errors, keystrokes),
    );
    persistWebBackup(engine);
    return res;
  },

  async resolveGameKeystroke(
    event: KeyInputEvent,
    candidateWords: string[],
  ): Promise<GameKeyResult_Serialize> {
    if (isTauriRuntime()) return commands.resolveGameKeystroke(event, candidateWords);
    const engine = await getWasmEngine();
    const res = parseJson<GameKeyResult_Serialize>(
      engine.resolve_game_keystroke(JSON.stringify(event), JSON.stringify(candidateWords)),
    );
    if (res.popped) {
      persistWebBackup(engine);
    }
    return res;
  },

  async processKeyEvent(event: KeyInputEvent): Promise<KeyEventDelta_Serialize> {
    if (isTauriRuntime()) return commands.processKeyEvent(event);
    const engine = await getWasmEngine();
    const delta = parseJson<KeyEventDelta_Serialize>(
      engine.process_key_event(JSON.stringify(event)),
    );
    if (delta.line_completed || delta.newly_unlocked_key) {
      persistWebBackup(engine);
    }
    return delta;
  },

  async finishSession(): Promise<SessionSummary> {
    if (isTauriRuntime()) return commands.finishSession();
    const engine = await getWasmEngine();
    const summary = parseJson<SessionSummary>(engine.finish_session());
    persistWebBackup(engine);
    return summary;
  },

  async getAnalytics(layout: LayoutKind): Promise<AnalyticsSnapshot_Serialize> {
    if (isTauriRuntime()) return commands.getAnalytics(layout);
    const engine = await getWasmEngine();
    return parseJson<AnalyticsSnapshot_Serialize>(engine.get_analytics(layout));
  },

  async updateSettings(settings: AppSettings): Promise<AppSettings> {
    if (isTauriRuntime()) return commands.updateSettings(settings);
    const engine = await getWasmEngine();
    const saved = parseJson<AppSettings>(engine.update_settings(JSON.stringify(settings)));
    persistWebBackup(engine);
    return saved;
  },

  async exportBackup(): Promise<string | null> {
    const filename = `aksharflow-backup-${new Date().toISOString().slice(0, 10)}.json`;
    if (isTauriRuntime()) {
      const path = await saveFileDialog({
        title: "Export AksharFlow Progress",
        defaultPath: filename,
        filters: [{ name: "JSON Backup", extensions: ["json"] }],
      });
      if (!path) return null;
      const result = await commands.exportBackupFile(path);
      return result.path;
    }
    const engine = await getWasmEngine();
    const json = engine.export_backup_json();
    persistWebBackup(engine);
    downloadJsonFile(filename, json);
    return filename;
  },

  async importBackup(replace: boolean): Promise<BootstrapSnapshot_Serialize | null> {
    if (isTauriRuntime()) {
      const selected = await openFileDialog({
        title: "Import AksharFlow Progress",
        multiple: false,
        filters: [{ name: "JSON Backup", extensions: ["json"] }],
      });
      if (!selected || typeof selected !== "string") return null;
      return commands.importBackupFile(selected, replace);
    }
    const raw = await pickJsonFileText();
    if (!raw) return null;
    const engine = await getWasmEngine();
    const boot = parseJson<BootstrapSnapshot_Serialize>(engine.import_backup_json(raw, replace));
    persistWebBackup(engine);
    return boot;
  },

  async resetLayoutProgress(layout: LayoutKind): Promise<BootstrapSnapshot_Serialize> {
    if (isTauriRuntime()) return commands.resetLayoutProgress(layout);
    const engine = await getWasmEngine();
    const boot = parseJson<BootstrapSnapshot_Serialize>(engine.reset_layout_progress(layout));
    persistWebBackup(engine);
    return boot;
  },

  async applyStartingLevel(
    layout: LayoutKind,
    level: StartingLevel,
  ): Promise<BootstrapSnapshot_Serialize> {
    if (isTauriRuntime()) return commands.applyStartingLevel(layout, level);
    const engine = await getWasmEngine();
    const boot = parseJson<BootstrapSnapshot_Serialize>(
      engine.apply_starting_level(layout, level),
    );
    persistWebBackup(engine);
    return boot;
  },

  async listExamPassages(): Promise<ExamPassage_Serialize[]> {
    if (isTauriRuntime()) return commands.listExamPassages();
    const engine = await getWasmEngine();
    return parseJson<ExamPassage_Serialize[]>(engine.list_exam_passages());
  },

  async saveCustomPassage(
    title: string,
    language: string,
    content: string,
  ): Promise<CustomPassage> {
    if (isTauriRuntime()) return commands.saveCustomPassage(title, language, content);
    const engine = await getWasmEngine();
    const saved = parseJson<CustomPassage>(engine.save_custom_passage(title, language, content));
    persistWebBackup(engine);
    return saved;
  },

  async listCustomPassages(): Promise<CustomPassage[]> {
    if (isTauriRuntime()) return commands.listCustomPassages();
    const engine = await getWasmEngine();
    return parseJson<CustomPassage[]>(engine.list_custom_passages());
  },

  async getLayoutKeycaps(layout: LayoutKind): Promise<KeycapDescriptor_Serialize[]> {
    if (isTauriRuntime()) return commands.getLayoutKeycaps(layout);
    const engine = await getWasmEngine();
    return parseJson<KeycapDescriptor_Serialize[]>(engine.get_layout_keycaps(layout));
  },
};
