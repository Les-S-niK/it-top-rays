import "./style.css";
import { initScene } from "./scene";
import { initResult } from "./result";

const sceneCanvas = document.querySelector<HTMLCanvasElement>(
    "#scene-canvas",
);

const resultCanvas = document.querySelector<HTMLCanvasElement>(
    "#result-canvas",
);

const statusBar = document.querySelector<HTMLElement>(
    "#status-bar",
);

if (!sceneCanvas || !resultCanvas || !statusBar) {
    throw new Error("Не удалось найти необходимые элементы страницы");
}

initScene(sceneCanvas, statusBar);
initResult(resultCanvas);
