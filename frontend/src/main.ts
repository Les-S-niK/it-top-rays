
import "./style.css";
import { initScene } from "./scene";
import { simulate } from "./result/api";
import { RayAnimator } from "./result/animator";

const ANIMATION_DURATION_MS = 1000;

function requireElement<T extends HTMLElement>(id: string): T {
    const el = document.getElementById(id);
    if (!el) {
        throw new Error(`Не найден элемент #${id}`);
    }
    return el as T;
}

const sceneCanvas = requireElement<HTMLCanvasElement>("scene-canvas");
const resultCanvas = requireElement<HTMLCanvasElement>("result-canvas");
const panel = requireElement<HTMLElement>("panel");
const statusBar = requireElement<HTMLElement>("status-bar");

const sceneApi = initScene({
    sceneCanvas,
    resultCanvas,
    panel,
});

const resultContext = resultCanvas.getContext("2d");

if (!resultContext) {
    throw new Error("Не удалось получить 2D-контекст Canvas результата");
}

const animator = new RayAnimator(resultContext);

sceneApi.setOnRun(async (request) => {
    sceneApi.setBlocked(true);
    animator.stop();
    sceneApi.clearResult();

    statusBar.textContent = "Отправка запроса на Backend...";

    try {
        const response = await simulate(request);

        statusBar.textContent = "Воспроизведение анимации...";

        animator.start(
            response.rays,
            ANIMATION_DURATION_MS,
            () => {
                sceneApi.setBlocked(false);

                statusBar.textContent =
                    `Готово. Лучей: ${response.stats.totalRays}, ` +
                    `отражений: ${response.stats.totalBounces}.`;
            },
        );
    } catch (error) {
        sceneApi.clearResult();
        sceneApi.setBlocked(false);

        statusBar.textContent = error instanceof Error
            ? `Ошибка: ${error.message}`
            : "Произошла неизвестная ошибка.";
    }
});

(window as unknown as { __sceneApi: typeof sceneApi }).__sceneApi = sceneApi;
