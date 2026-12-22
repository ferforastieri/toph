import Image from "next/image";
import { useTranslations } from "next-intl";
import { gameClassIds, type GameClassId } from "./model";

type Props = {
  selected: GameClassId;
  onSelect: (id: GameClassId) => void;
  className?: string;
};

export function ClassChooser({ selected, onSelect, className = "" }: Props) {
  const t = useTranslations("Classes");
  return (
    <div className={`grid grid-cols-9 gap-2 max-[1050px]:grid-cols-3 max-[520px]:gap-1 ${className}`} role="group" aria-label={t("chooseAria")}>
      {gameClassIds.map(id => {
        const name = t(`items.${id}.name`);
        return (
          <button
            className="toph-class-option grid place-items-center pb-5 text-center"
            key={id}
            type="button"
            aria-pressed={id === selected}
            aria-label={t("showEvolution", { name })}
            onClick={() => onSelect(id)}
          >
            <Image className="w-full max-w-32" src={`/media/classes/${id}.svg`} alt="" width={400} height={400} />
            <span className="-mt-4 text-sm font-semibold uppercase tracking-[.055em] max-[600px]:-mt-1 max-[600px]:text-[clamp(.68rem,3.1vw,.84rem)] max-[600px]:normal-case max-[600px]:tracking-normal">{name}</span>
          </button>
        );
      })}
    </div>
  );
}
