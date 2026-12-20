
import type {
  SceneObject,
  SimulationRequest,
  Source,
} from "../shared/schemas/request";
import type { SceneModel } from "./model";

export type Tool = "source" | "square" | "triangle" | "circle" | "erase";

export const OBJECT_SIZE = 60;
export const TRIANGLE_ORIENTATION = "up" as const;
export const CIRCLE_RADIUS = OBJECT_SIZE / 2;

const SOURCE_HIT_RADIUS = 10;

function pointInTriangle(
  px: number,
  py: number,
  x1: number,
  y1: number,
  x2: number,
  y2: number,
  x3: number,
  y3: number,
): boolean {
  const sign = (
      ax: number,
      ay: number,
      bx: number,
      by: number,
      cx: number,
      cy: number,
  ): number => (ax - cx) * (by - cy) - (bx - cx) * (ay - cy);

  const d1 = sign(px, py, x1, y1, x2, y2);
  const d2 = sign(px, py, x2, y2, x3, y3);
  const d3 = sign(px, py, x3, y3, x1, y1);

  const hasNeg = d1 < 0 || d2 < 0 || d3 < 0;
  const hasPos = d1 > 0 || d2 > 0 || d3 > 0;

  return !(hasNeg && hasPos);
}

function hitsObject(obj: SceneObject, x: number, y: number): boolean {
  if (obj.type === "square") {
      const size = obj.size ?? OBJECT_SIZE;

      return (
          x >= obj.x &&
          x <= obj.x + size &&
          y >= obj.y &&
          y <= obj.y + size
      );
  }

  if (obj.type === "circle") {
      const radius = obj.radius ?? CIRCLE_RADIUS;

      return Math.hypot(x - obj.x, y - obj.y) <= radius;
  }

  const size = obj.size ?? OBJECT_SIZE;
  const half = size / 2;
  const orientation = obj.orientation ?? TRIANGLE_ORIENTATION;

  if (orientation === "up") {
      return pointInTriangle(
          x, y,
          obj.x + half, obj.y,
          obj.x, obj.y + size,
          obj.x + size, obj.y + size,
      );
  }

  return pointInTriangle(
      x, y,
      obj.x, obj.y,
      obj.x + size, obj.y,
      obj.x + half, obj.y + size,
  );
}

export type HitTarget =
  | { kind: "source"; source: Source }
  | { kind: "object"; object: SceneObject };

export function hitTest(
  state: SimulationRequest,
  x: number,
  y: number,
): HitTarget | null {
  for (let i = state.sources.length - 1; i >= 0; i--) {
      const source = state.sources[i];

      if (Math.hypot(x - source.x, y - source.y) <= SOURCE_HIT_RADIUS) {
          return { kind: "source", source };
      }
  }

  for (let i = state.objects.length - 1; i >= 0; i--) {
      const object = state.objects[i];

      if (hitsObject(object, x, y)) {
          return { kind: "object", object };
      }
  }

  return null;
}

export interface ToolsApi {
  setTool(tool: Tool): void;
  getTool(): Tool;
  dispose(): void;
}

export interface ToolsOptions {
  canvas: HTMLCanvasElement;
  model: SceneModel;
  onChange?: () => void;
}

export function createTools(options: ToolsOptions): ToolsApi {
  const { canvas, model, onChange } = options;
  let activeTool: Tool = "source";

  function handleClick(event: MouseEvent): void {
      const rect = canvas.getBoundingClientRect();
      const x = event.clientX - rect.left;
      const y = event.clientY - rect.top;

      if (activeTool === "erase") {
          const target = hitTest(model.getState(), x, y);

          if (target) {
              const id = target.kind === "source"
                  ? target.source.id
                  : target.object.id;

              model.removeById(id);
              onChange?.();
          }

          return;
      }

      if (activeTool === "source") {
          model.addSource(x, y);
      } else if (activeTool === "square") {
          model.addObject("square", x - OBJECT_SIZE / 2, y - OBJECT_SIZE / 2, {
              size: OBJECT_SIZE,
          });
      } else if (activeTool === "triangle") {
          model.addObject("triangle", x - OBJECT_SIZE / 2, y - OBJECT_SIZE / 2, {
              size: OBJECT_SIZE,
              orientation: TRIANGLE_ORIENTATION,
          });
      } else if (activeTool === "circle") {
          model.addObject("circle", x, y, {
              radius: CIRCLE_RADIUS,
          });
      }

      onChange?.();
  }

  canvas.addEventListener("click", handleClick);

  return {
      setTool(tool: Tool): void {
          activeTool = tool;
      },

      getTool(): Tool {
          return activeTool;
      },

      dispose(): void {
          canvas.removeEventListener("click", handleClick);
      },
  };
}
