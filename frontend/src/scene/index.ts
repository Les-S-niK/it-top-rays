import type { SimulationRequest } from "../shared/schemas/request";
import { createSceneModel } from "./model";
import { renderScene } from "./renderer";
import { createTools, type ToolsApi } from "./tools";
import { createPanel, type PanelApi } from "./panel";

export interface InitSceneOptions {
  sceneCanvas: HTMLCanvasElement;
  resultCanvas: HTMLCanvasElement;
  panel: HTMLElement;
  onRun?: (request: SimulationRequest) => void;
}

export interface SceneApi {
  getState(): SimulationRequest;
  toRequest(): SimulationRequest;
  setOnRun(handler: ((request: SimulationRequest) => void) | null): void;
  setBlocked(blocked: boolean): void;
  clearResult(): void;
  dispose(): void;
}

function requireContext(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const ctx = canvas.getContext("2d");
  if (!ctx) {
    throw new Error("Не удалось получить 2D-контекст");
  }
  return ctx;
}

function resizeCanvasToDpr(canvas: HTMLCanvasElement): void {
  const dpr = window.devicePixelRatio || 1;
  const rect = canvas.getBoundingClientRect();
  const w = Math.max(1, Math.round(rect.width * dpr));
  const h = Math.max(1, Math.round(rect.height * dpr));
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
  const ctx = canvas.getContext("2d");
  if (!ctx) {
    throw new Error("Не удалось получить 2D-контекст");
  }
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
}

export function initScene(options: InitSceneOptions): SceneApi {
  const { sceneCanvas, resultCanvas, panel } = options;

  const sceneCtx = requireContext(sceneCanvas);

  const model = createSceneModel();

  let runHandler: ((request: SimulationRequest) => void) | null =
    options.onRun ?? null;
  let blocked = false;

  function render(): void {
    renderScene(sceneCtx, model.getState());
  }

  function resizeAll(): void {
    resizeCanvasToDpr(sceneCanvas);
    resizeCanvasToDpr(resultCanvas);
    const rect = sceneCanvas.getBoundingClientRect();
    model.setSceneSize(rect.width, rect.height);
    render();
  }

  resizeAll();
  window.addEventListener("resize", resizeAll);

  function setBlocked(next: boolean): void {
    blocked = next;
    sceneCanvas.style.pointerEvents = next ? "none" : "";
    panel.classList.toggle("panel-blocked", next);
    const controls = panel.querySelectorAll<HTMLButtonElement | HTMLInputElement>(
      "button, input",
    );
    controls.forEach((el) => {
      el.disabled = next;
    });
  }

  const tools: ToolsApi = createTools({
    canvas: sceneCanvas,
    model,
    onChange: render,
  });

  // Оборачиваем setTool, чтобы при blocked=true инструмент не менялся.
  const wrappedTools: ToolsApi = {
    setTool(tool) {
      if (blocked) return;
      tools.setTool(tool);
    },
    getTool: tools.getTool,
    dispose: tools.dispose,
  };

  function clearResult(): void {
    const canvas = resultCanvas;
    const ctx = requireContext(canvas);
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.restore();
  }

  const panelApi: PanelApi = createPanel({
    panel,
    model,
    tools: wrappedTools,
    onRun: (request) => {
      if (blocked) return;
      runHandler?.(request);
    },
    onClearResult: () => {
      if (blocked) return;
      clearResult();
    },
  });

  return {
    getState: () => model.getState(),
    toRequest: () => model.toRequest(),
    setOnRun(handler) {
      runHandler = handler;
    },
    setBlocked,
    clearResult,
    dispose() {
      window.removeEventListener("resize", resizeAll);
      tools.dispose();
      panelApi.dispose();
    },
  };
}