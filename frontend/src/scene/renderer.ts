import type {
    SceneObject,
    SimulationRequest,
    Source,
  } from "../shared/schemas/request";
  
  const COLORS = {
    object: "#37474f",
    objectStroke: "#263238",
    source: "#f57c00",
    sourceLabel: "#f57c00",
  };
  
  const SOURCE_DOT_RADIUS = 5;
  const SOURCE_LABEL_FONT = "11px system-ui, sans-serif";
  const DEFAULT_OBJECT_SIZE = 60;
  const OBJECT_STROKE_WIDTH = 1;
  
  function drawSource(ctx: CanvasRenderingContext2D, source: Source): void {
    ctx.save();
  
    ctx.fillStyle = COLORS.source;
    ctx.beginPath();
    ctx.arc(source.x, source.y, SOURCE_DOT_RADIUS, 0, Math.PI * 2);
    ctx.fill();
  
    ctx.fillStyle = COLORS.sourceLabel;
    ctx.font = SOURCE_LABEL_FONT;
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    ctx.fillText(source.id, source.x, source.y + SOURCE_DOT_RADIUS + 3);
  
    ctx.restore();
  }
  
  function drawSquare(ctx: CanvasRenderingContext2D, obj: SceneObject): void {
    const size = obj.size ?? DEFAULT_OBJECT_SIZE;
    const half = size / 2;
  
    ctx.save();
    ctx.fillStyle = COLORS.object;
    ctx.strokeStyle = COLORS.objectStroke;
    ctx.lineWidth = OBJECT_STROKE_WIDTH;
  
    ctx.beginPath();
    ctx.rect(obj.x - half, obj.y - half, size, size);
    ctx.fill();
    ctx.stroke();
    ctx.restore();
  }
  
  function drawTriangle(ctx: CanvasRenderingContext2D, obj: SceneObject): void {
    const size = obj.size ?? DEFAULT_OBJECT_SIZE;
    const half = size / 2;
    const orientation = obj.orientation ?? "up";
  
    ctx.save();
    ctx.fillStyle = COLORS.object;
    ctx.strokeStyle = COLORS.objectStroke;
    ctx.lineWidth = OBJECT_STROKE_WIDTH;
  
    ctx.beginPath();
    if (orientation === "up") {
      ctx.moveTo(obj.x, obj.y - half);
      ctx.lineTo(obj.x - half, obj.y + half);
      ctx.lineTo(obj.x + half, obj.y + half);
    } else {
      ctx.moveTo(obj.x, obj.y + half);
      ctx.lineTo(obj.x - half, obj.y - half);
      ctx.lineTo(obj.x + half, obj.y - half);
    }
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
    ctx.restore();
  }
  
  function drawCircle(ctx: CanvasRenderingContext2D, obj: SceneObject): void {
    const radius = obj.radius ?? DEFAULT_OBJECT_SIZE / 2;
  
    ctx.save();
    ctx.fillStyle = COLORS.object;
    ctx.strokeStyle = COLORS.objectStroke;
    ctx.lineWidth = OBJECT_STROKE_WIDTH;
  
    ctx.beginPath();
    ctx.arc(obj.x, obj.y, radius, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();
    ctx.restore();
  }
  
  function drawObject(ctx: CanvasRenderingContext2D, obj: SceneObject): void {
    switch (obj.type) {
      case "square":
        drawSquare(ctx, obj);
        break;
      case "triangle":
        drawTriangle(ctx, obj);
        break;
      case "circle":
        drawCircle(ctx, obj);
        break;
    }
  }
  
  export function renderScene(
    ctx: CanvasRenderingContext2D,
    state: SimulationRequest,
  ): void {
    const canvas = ctx.canvas;
  
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.restore();
  
    for (const obj of state.objects) {
      drawObject(ctx, obj);
    }
    for (const source of state.sources) {
      drawSource(ctx, source);
    }
  }