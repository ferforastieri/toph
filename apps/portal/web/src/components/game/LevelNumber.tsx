import { useId } from "react";

// Each silhouette spans [0, width] and shares the same 100-unit cap height.
// The narrow facets follow the lit edge of each stroke, like the Toph seal.
const figures = [
  {
    width: 72,
    outline: "M36 0C43 9 72 9 72 50S43 91 36 100C29 91 0 91 0 50S29 9 36 0ZM36 11C13 23 13 77 36 89C59 77 59 23 36 11Z",
    facet: "M35 5C8 15 4 38 6 57Q8 24 35 5M37 95Q66 83 66 48Q62 78 37 95",
  },
  {
    width: 50,
    outline: "M0 25Q22 13 34 0L33 22V76Q33 90 50 92L50 99Q25 94 0 99V92Q15 90 15 76V29L1 35Z",
    facet: "M5 26L30 9L19 24V75L17 85Q23 81 23 68V20ZM24 89L41 95L18 92Z",
  },
  {
    width: 68,
    outline: "M1 34C4 11 20 3 36 0C50 4 65 10 65 29C65 49 40 58 16 82Q28 77 42 81Q57 85 68 68L62 99C41 91 20 101 0 99V90C10 68 46 48 46 27C46 9 20 3 12 28L21 29L10 43Z",
    facet: "M34 5Q57 12 54 33Q64 13 34 5M5 89Q18 80 39 85L55 84Q41 94 22 88Z",
  },
  {
    width: 67,
    outline: "M1 29Q9 6 35 0C65 5 76 29 46 46C80 55 72 93 33 100Q10 96 0 77L11 65Q17 85 33 90C55 85 53 55 31 54L16 56L22 44C54 38 51 10 33 10Q18 13 11 35Z",
    facet: "M34 5Q65 15 50 34Q56 14 34 5M32 49C62 49 73 77 43 92Q73 65 32 49",
  },
  {
    width: 74,
    outline: "M0 62L45 5L61 0Q56 12 56 23V58Q67 58 74 51L70 70H56V80Q56 91 66 94V100Q47 96 29 100V94Q39 91 39 80V70H17L0 74ZM15 58H39V26Z",
    facet: "M43 17L52 8L43 58ZM6 65L16 61H65L48 65Z",
  },
  {
    width: 65,
    outline: "M10 3Q43 10 65 0L59 24Q42 18 19 20L15 40C45 31 65 45 65 67Q65 91 31 100Q9 95 0 78L12 66Q16 84 32 90C58 82 50 41 4 53Z",
    facet: "M13 8Q41 14 59 6L46 13L17 15ZM20 44Q58 41 58 70Q54 47 20 44",
  },
  {
    width: 70,
    outline: "M62 0L58 12C37 15 22 31 19 48Q28 40 42 37C81 39 79 89 36 100Q0 91 0 57Q0 10 62 0ZM19 59Q17 80 36 90Q54 81 50 61Q45 38 19 59Z",
    facet: "M45 8Q8 24 6 62Q3 23 45 8M36 43Q63 42 64 69Q57 47 36 43",
  },
  {
    width: 69,
    outline: "M4 0Q32 7 69 2V12Q58 28 52 39L61 36L56 48L47 51Q38 76 40 95L18 100Q20 77 30 56L18 61L23 49L36 45Q43 31 53 19H25Q9 19 0 36Z",
    facet: "M8 6Q32 11 60 6L49 12H12ZM25 92Q27 66 49 36Q33 62 25 92",
  },
  {
    width: 70,
    outline: "M35 0C70 8 77 30 51 47C83 65 71 91 35 100C0 91 -13 66 19 49C-7 32 0 8 35 0ZM35 10Q4 24 42 42Q60 21 35 10ZM27 54Q4 76 35 90Q70 75 27 54Z",
    facet: "M12 16Q0 37 35 50Q82 71 48 89Q73 70 29 52Q-4 35 12 16M35 5Q62 13 58 30Q56 15 35 5",
  },
  {
    width: 70,
    outline: "M8 100L12 88C33 85 48 69 51 52Q42 60 28 63C-11 61 -9 11 34 0Q70 9 70 43Q70 90 8 100ZM51 41Q53 20 34 10Q16 19 20 39Q25 62 51 41Z",
    facet: "M34 5Q4 17 7 41Q8 23 34 5M64 34Q67 77 19 92Q62 75 64 34",
  },
];

export function LevelNumber({ value, className }: { value: number; className?: string }) {
  const id = useId();
  const gap = 8;
  let width = 0;
  const digits = [];
  for (const digit of String(value)) {
    const figure = figures[Number(digit)];
    if (width > 0) width += gap;
    digits.push({ ...figure, x: width });
    width += figure.width;
  }

  return (
    <span className={className}>
      <span className="sr-only">{value}</span>
      <svg aria-hidden="true" viewBox={`-4 -4 ${width + 8} 108`} className="level-number" shapeRendering="geometricPrecision">
        <defs>
          <linearGradient id={id} x2=".15" y2="1">
            <stop stopColor="#fffde2" /><stop offset=".2" stopColor="#ffdc89" />
            <stop offset=".43" stopColor="#df9844" /><stop offset=".5" stopColor="#ffe8a1" />
            <stop offset=".56" stopColor="#fffad7" /><stop offset=".85" stopColor="#d28e40" />
            <stop offset="1" stopColor="#fff1b1" />
          </linearGradient>
        </defs>
        {digits.map(digit => (
          <g key={digit.x} transform={`translate(${digit.x} 0)`}>
            <path d={digit.outline} fill={`url(#${id})`} fillRule="evenodd" stroke="#fff0ba" strokeWidth="1.8" strokeLinejoin="round" />
            <path d={digit.facet} fill="#fffde1" />
          </g>
        ))}
      </svg>
    </span>
  );
}
