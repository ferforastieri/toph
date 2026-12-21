import type { CSSProperties } from "react";

type Props = { value: number; max: number; onChange: (value: number) => void };

/** Wrap in a label to provide the accessible name. */
export function Range({ value, max, onChange }: Props) {
  return (
    <input
      className="toph-range"
      type="range"
      min="0"
      max={max}
      value={value}
      style={{ "--fill": `${100 * value / max}%` } as CSSProperties}
      onChange={event => onChange(event.target.valueAsNumber)}
    />
  );
}
