import type { SimulationRequest } from "../shared/schemas/request";
import type { SceneModel } from "./model";
import type { Tool, ToolsApi } from "./tools";

export interface PanelOptions {
  panel: HTMLElement;
  model: SceneModel;
  tools: ToolsApi;
  onRun?: (request: SimulationRequest) => void;
  onClearResult?: () => void;
}

export interface PanelApi {
  dispose(): void;
}

const TOOL_ITEMS: ReadonlyArray<{ tool: Tool; label: string }> = [
  { tool: "source", label: "Источник" },
  { tool: "square", label: "Квадрат" },
  { tool: "triangle", label: "Треугольник" },
  { tool: "circle", label: "Круг" },
  { tool: "erase", label: "Удаление" },
];

interface ValidationResult {
  valid: boolean;
  value?: number;
  message?: string;
}

function createSection(title: string): HTMLElement {
  const section = document.createElement("section");
  section.className = "panel-section";

  const heading = document.createElement("h2");
  heading.className = "panel-section-title";
  heading.textContent = title;

  section.appendChild(heading);
  return section;
}

function createNumberField(
  labelText: string,
  initialValue: number,
  attrs: { min: string; max?: string; step: string },
  validate: (raw: string) => ValidationResult,
  onValid: (value: number) => void,
  cleanups: Array<() => void>,
): HTMLDivElement {
  const wrapper = document.createElement("div");
  wrapper.className = "field";

  const label = document.createElement("label");
  label.textContent = labelText;

  const input = document.createElement("input");
  input.type = "number";
  input.min = attrs.min;
  if (attrs.max !== undefined) {
    input.max = attrs.max;
  }
  input.step = attrs.step;
  input.value = String(initialValue);
  input.setAttribute("aria-invalid", "false");

  const error = document.createElement("div");
  error.className = "field-error";
  error.setAttribute("aria-live", "polite");

  const handleInput = (): void => {
    const result = validate(input.value);
    if (result.valid && result.value !== undefined) {
      input.setAttribute("aria-invalid", "false");
      error.textContent = "";
      onValid(result.value);
    } else {
      input.setAttribute("aria-invalid", "true");
      error.textContent = result.message ?? "Некорректное значение";
    }
  };

  input.addEventListener("input", handleInput);
  cleanups.push(() => input.removeEventListener("input", handleInput));

  wrapper.append(label, input, error);
  return wrapper;
}

export function createPanel(options: PanelOptions): PanelApi {
  const { panel, model, tools, onRun, onClearResult } = options;
  const cleanups: Array<() => void> = [];

  // --- Инструменты ---
  const toolsSection = createSection("Инструменты");
  const toolButtonsContainer = document.createElement("div");
  toolButtonsContainer.className = "tool-buttons";

  const toolButtons = new Map<Tool, HTMLButtonElement>();

  function syncActiveTool(): void {
    const activeTool = tools.getTool();
    for (const [tool, button] of toolButtons) {
      const isActive = tool === activeTool;
      button.classList.toggle("active", isActive);
      button.setAttribute("aria-pressed", String(isActive));
    }
  }

  for (const item of TOOL_ITEMS) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "tool-button";
    button.textContent = item.label;

    const handleClick = (): void => {
      tools.setTool(item.tool);
      syncActiveTool();
    };

    button.addEventListener("click", handleClick);
    cleanups.push(() => button.removeEventListener("click", handleClick));

    toolButtons.set(item.tool, button);
    toolButtonsContainer.appendChild(button);
  }

  syncActiveTool();
  toolsSection.appendChild(toolButtonsContainer);

  // --- Настройки ---
  const settingsSection = createSection("Настройки симуляции");
  const initialSettings = model.getState().settings;

  const raysField = createNumberField(
    "Лучей на источник",
    initialSettings.raysPerSource,
    { min: "1", step: "1" },
    (raw) => {
      const trimmed = raw.trim();
      if (trimmed === "") {
        return { valid: false, message: "Введите целое число ≥ 1" };
      }
      const n = Number(trimmed);
      if (!Number.isInteger(n) || n < 1) {
        return { valid: false, message: "Целое число ≥ 1" };
      }
      return { valid: true, value: n };
    },
    (value) => {
      model.updateSettings({ raysPerSource: value });
    },
    cleanups,
  );

  const reflectionField = createNumberField(
    "Шанс отражения (0–1)",
    initialSettings.reflectionChance,
    { min: "0", max: "1", step: "0.01" },
    (raw) => {
      const trimmed = raw.trim();
      if (trimmed === "") {
        return { valid: false, message: "Введите число от 0 до 1" };
      }
      const n = Number(trimmed);
      if (!Number.isFinite(n) || n < 0 || n > 1) {
        return { valid: false, message: "Число от 0 до 1" };
      }
      return { valid: true, value: n };
    },
    (value) => {
      model.updateSettings({ reflectionChance: value });
    },
    cleanups,
  );

  settingsSection.append(raysField, reflectionField);

  // --- Действия ---
  const actionsSection = document.createElement("section");
  actionsSection.className = "panel-section panel-actions";

  const runButton = document.createElement("button");
  runButton.type = "button";
  runButton.className = "action-button primary";
  runButton.textContent = "Запустить";

  const handleRun = (): void => {
    onRun?.(model.toRequest());
  };
  runButton.addEventListener("click", handleRun);
  cleanups.push(() => runButton.removeEventListener("click", handleRun));

  const clearButton = document.createElement("button");
  clearButton.type = "button";
  clearButton.className = "action-button";
  clearButton.textContent = "Очистить результат";

  const handleClear = (): void => {
    onClearResult?.();
  };
  clearButton.addEventListener("click", handleClear);
  cleanups.push(() => clearButton.removeEventListener("click", handleClear));

  actionsSection.append(runButton, clearButton);

  panel.replaceChildren(toolsSection, settingsSection, actionsSection);

  return {
    dispose(): void {
      for (const cleanup of cleanups) {
        cleanup();
      }
      panel.replaceChildren();
    },
  };
}