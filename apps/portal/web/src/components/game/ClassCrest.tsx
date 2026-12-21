import Image from "next/image";
import type { CSSProperties } from "react";
import { prestigeTiers, type PrestigeTier } from "./model";

type Props = {
  classId: string;
  tier: PrestigeTier["id"];
  selected?: boolean;
  priority?: boolean;
  className?: string;
  opacity?: number;
};

/** The order, class and selection are independent, aligned on a 400 × 400 canvas. */
export function ClassCrest({ classId, tier, selected, priority, className, opacity }: Props) {
  const material = prestigeTiers.find(item => item.id === tier);
  const style = { opacity, "--metal": material?.color } as CSSProperties;
  const layer = "col-start-1 row-start-1 size-full object-contain";
  return (
    <span aria-hidden="true" data-crest={classId} data-order={tier}
      className={`isolate grid aspect-square shrink-0 transition-opacity duration-300 ${className ?? ""}`} style={style}>
      <Image className={layer} src={`/media/prestige/${tier}.svg`} alt="" width={400} height={400} preload={priority} unoptimized />
      <span className="crest-core relative col-start-1 row-start-1">
        <Image className="relative size-full object-contain" src={`/media/classes/${classId}.svg`} alt="" width={400} height={400} preload={priority} unoptimized />
      </span>
      {selected && <Image className={layer} src="/media/prestige/selected.svg" alt="" width={400} height={400} preload={priority} unoptimized />}
    </span>
  );
}
