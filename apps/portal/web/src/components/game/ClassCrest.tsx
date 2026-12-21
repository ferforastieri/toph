import Image from "next/image";
import type { PrestigeTier } from "./model";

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
  return (
    <span aria-hidden="true" data-crest={classId} data-order={tier}
      className={`grid aspect-square shrink-0 transition-opacity duration-300 ${className ?? ""}`} style={{ opacity }}>
      {[`prestige/${tier}`, `classes/${classId}`, ...(selected ? ["prestige/selected"] : [])].map(layer => (
        <Image key={layer} className="col-start-1 row-start-1 size-full object-contain"
          src={`/media/${layer}.svg`} alt="" width={400} height={400} preload={priority} unoptimized />
      ))}
    </span>
  );
}
