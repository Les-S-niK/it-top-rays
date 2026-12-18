export function initScene(
    canvas: HTMLCanvasElement,
    statusBar: HTMLElement,
): void {
    const ctx = canvas.getContext("2d");

    if (!ctx) {
        throw new Error("Не удалось создать Canvas-контекст сцены");
    }
    const context = ctx;

    function resizeCanvas(): void {
        const rect = canvas.getBoundingClientRect();
        const dpr = window.devicePixelRatio || 1;

        canvas.width = Math.round(rect.width * dpr);
        canvas.height = Math.round(rect.height * dpr);

        context.setTransform(dpr, 0, 0, dpr, 0, 0);
    }

    const observer = new ResizeObserver(resizeCanvas);
    observer.observe(canvas);

    resizeCanvas();

    canvas.addEventListener("click", (event: MouseEvent) => {
        const rect = canvas.getBoundingClientRect();

        const x = event.clientX - rect.left;
        const y = event.clientY - rect.top;

        statusBar.textContent =
            `Координаты сцены: X: ${Math.round(x)}, Y: ${Math.round(y)}`;
    });
}
