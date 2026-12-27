/** Window size in CSS pixels. Must match SIDE in src-tauri/src/ring.rs. */
export const SIDE = 360;
export const RADIUS = 116;
export const BUBBLE = 62;
/** Pointing closer to the middle than this selects nothing. */
export const DEAD_ZONE = 44;

/** Offset of bubble `index` from the centre, clockwise from the top. */
export function offset(index: number, count: number): { x: number; y: number } {
  const angle = (2 * Math.PI * index) / count;
  return { x: RADIUS * Math.sin(angle), y: -RADIUS * Math.cos(angle) };
}

/**
 * The bubble in the direction of a point, or -1. Going by direction rather than
 * position means a quick flick works without landing on the bubble.
 */
export function hit(x: number, y: number, count: number, maxDistance = Infinity): number {
  const distance = Math.hypot(x, y);
  if (count === 0 || distance < DEAD_ZONE || distance > maxDistance) return -1;
  const turn = Math.atan2(x, -y) / (2 * Math.PI);
  return Math.round((turn + 1) * count) % count;
}
