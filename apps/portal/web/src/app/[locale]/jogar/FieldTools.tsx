import { useTranslations } from "next-intl";
import styles from "./player.module.css";

export function FieldTools({ exit, active, expanded, toggle }: {
  exit: string; active: boolean; expanded: boolean; toggle: () => void;
}) {
  const t = useTranslations("Play");
  return (
    <div className={styles.tools}>
      {active && (
        <button type="button" className={styles.tool} aria-label={t("map")} aria-pressed={expanded} onClick={toggle}>
          <svg viewBox="0 0 32 32" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinejoin="round" aria-hidden="true">
            <path d="M3 7L12 4L20 8L29 5V25L20 28L12 24L3 27Z" fill="#ceb16a" fillOpacity=".24"/>
            <path d="M12 4V24M20 8V28M5 21Q6 15 12 16T24 12" strokeDasharray="2 1.5"/>
            <path d="M22 9L27 14M27 9L22 14" strokeWidth="2"/>
          </svg>
          <span>{t("map")} · M</span>
        </button>
      )}
      {active && !expanded && (
        <details>
          <summary className={styles.tool} aria-label={t("controls")}>
            <svg viewBox="0 0 32 32" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinejoin="round" aria-hidden="true">
              <path d="M2 8Q9 6 16 11Q23 6 30 8V26Q23 24 16 28Q9 24 2 26Z" fill="#e6bd6a" fillOpacity=".18"/>
              <path d="M16 11V28M5 5Q11 4 16 9Q21 4 27 5M6 13L12 14M6 17L12 18M6 21L10 21M20 14L26 13M20 18L26 17M20 22L25 21"/>
            </svg>
            <span>{t("controls")}</span>
          </summary>
          <p className={styles.guide} id="controls"><strong>{t("controls")}</strong>{t("instructions")}</p>
        </details>
      )}
      <a href={exit} className={styles.tool} aria-label={t("exit")}>
        <svg viewBox="0 0 32 32" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round" aria-hidden="true">
          <path d="M5 28V13Q5 6 15 3Q25 6 25 13V28M9 28V13Q9 8 15 7Q21 8 21 13V28M2 28H28"/>
          <path d="M15 12L29 12V22H15Z" fill="#0a342f" stroke="none"/>
          <path d="M13 17H30M19 11L13 17L19 23" strokeWidth="2.5"/>
        </svg>
        <span>{t("exit")}</span>
      </a>
    </div>
  );
}
