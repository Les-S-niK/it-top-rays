import "./style.css";

const sceneCanvas = document.getElementById("scene-canvas") as HTMLCanvasElement | null;
const resultCanvas = document.getElementById("result-canvas") as HTMLCanvasElement | null;
const statusBar = document.getElementById("status-bar");

if (!sceneCanvas || !resultCanvas || !statusBar) {
  throw new Error("Не найдены элементы разметки");
}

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

function resizeAll(): void {
    if (sceneCanvas) resizeCanvas(sceneCanvas);
    if (resultCanvas) resizeCanvas(resultCanvas);
}

resizeAll();
window.addEventListener("resize", resizeAll);

sceneCanvas.addEventListener("click", (event) => {
  const rect = sceneCanvas.getBoundingClientRect();
  const x = Math.round(event.clientX - rect.left);
  const y = Math.round(event.clientY - rect.top);
  statusBar.textContent = `Клик: x=${x}, y=${y}`;
});