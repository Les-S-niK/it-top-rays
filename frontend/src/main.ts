import "./style.css";
import { createSceneModel } from "./scene/model";
import { renderScene } from "./scene/renderer";
import { createTools } from "./scene/tools";
import { createPanel } from "./scene/panel";

function requireElement<T extends HTMLElement>(id: string): T {
  const el = document.getElementById(id);
  if (!el) {
    throw new Error(`Не найден элемент #${id}`);
  }
  return el as T;
}

function requireContext(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const ctx = canvas.getContext("2d");
  if (!ctx) {
    throw new Error("Не удалось получить 2D-контекст");
  }
  return ctx;
}

const sceneCanvas = requireElement<HTMLCanvasElement>("scene-canvas");
const resultCanvas = requireElement<HTMLCanvasElement>("result-canvas");
const panelElement = requireElement<HTMLElement>("panel");

const sceneCtx = requireContext(sceneCanvas);

function resizeCanvas(canvas: HTMLCanvasElement): void {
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

const model = createSceneModel();

function render(): void {
  renderScene(sceneCtx, model.getState());
}

function resizeAll(): void {
  resizeCanvas(sceneCanvas);
  resizeCanvas(resultCanvas);
  const rect = sceneCanvas.getBoundingClientRect();
  model.setSceneSize(rect.width, rect.height);
  render();
}

resizeAll();
window.addEventListener("resize", resizeAll);

const tools = createTools({
  canvas: sceneCanvas,
  model,
  onChange: render,
});

createPanel({
  panel: panelElement,
  model,
  tools,
  onRun: (request) => {
    console.log("RUN request:", request);
  },
  onClearResult: () => {
    console.log("CLEAR result");
  },
});