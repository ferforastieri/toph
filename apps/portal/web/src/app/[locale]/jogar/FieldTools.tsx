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
            <circle cx="16" cy="16" r="11" fill="#092935"/>
            <path d="M16 1L19 13L31 16L19 19L16 31L13 19L1 16L13 13Z" fill="#ebbd74"/>
            <path d="M6 26L13 13L26 6L19 19Z" fill="#08ad90"/>
            <path d="M6 26L13 13L26 6L16 16Z" stroke="none" fill="#adffe2"/>
          </svg>
          <span>{t("map")} · M</span>
        </button>
      )}
      {active && !expanded && (
        <details>
          <summary className={styles.tool} aria-label={t("controls")}>
            <svg viewBox="0 0 32 32" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinejoin="round" aria-hidden="true">
              <path d="M2 8Q9 6 16 11Q23 6 30 8V26Q23 24 16 28Q9 24 2 26Z" fill="#0c6259"/>
              <path d="M16 11V28M5 5Q11 4 16 9Q21 4 27 5M6 13L12 14M6 17L12 18M6 21L10 21"/>
              <path d="M23 10Q24 16 28 16Q24 17 23 23Q22 17 18 16Q22 16 23 10Z" fill="#afffdb"/>
            </svg>
            <span>{t("controls")}</span>
          </summary>
          <p className={styles.guide} id="controls"><strong>{t("controls")}</strong>{t("instructions")}</p>
        </details>
      )}
      <a href={exit} className={styles.tool} aria-label={t("exit")}>
        <svg viewBox="0 0 32 32" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round" aria-hidden="true">
          <path d="M3 28L6 24V13Q6 7 15 2Q24 7 24 13V24L27 28Z" fill="#0b7568"/>
          <path d="M10 27V14Q10 9 15 7Q20 9 20 14V27Z" fill="#001b25"/>
          <path d="M12 17L20 10V14H31V20H20V24Z" stroke="#093433" fill="#ffdf91"/>
        </svg>
        <span>{t("exit")}</span>
      </a>
    </div>
  );
}
