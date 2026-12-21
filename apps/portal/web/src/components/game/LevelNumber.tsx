import { useId } from "react";

// Lining figures with flared serifs. Keep a constant advance while the level changes.
const figures = [
  "M34 2C77 2 78 98 34 98C-9 98 -8 2 34 2ZM32 10C12 10 15 90 36 90C56 90 53 10 32 10Z",
  "M8 22L40 2H44V78Q44 90 61 90V96H9V90Q26 90 26 78V22L10 28Z",
  "M5 31C6 -8 63 -8 63 26Q63 47 19 80H45Q56 80 60 68H65L60 96H4V88C19 72 45 48 45 28C45 4 16 9 12 32Z",
  "M5 23Q13 -1 37 2C66 3 69 33 43 45C77 46 71 95 34 98Q4 100 4 80Q14 76 21 86C42 105 62 54 29 52H20V45C56 37 40 -10 11 27Z",
  "M2 65L44 3H55V62H66V73H55V84Q55 90 63 90V96H27V90Q38 90 38 84V73H2ZM13 62H38V25Z",
  "M16 4H51L60 1L55 20H21L17 38C88 29 72 104 26 98Q3 95 4 80Q13 75 22 86C42 104 65 43 9 49Z",
  "M59 3V9Q27 14 22 46C62 18 84 93 38 98C-9 102 -9 4 59 3ZM21 55C18 98 48 102 48 70Q47 38 21 55Z",
  "M8 1L17 4H65V12Q35 69 33 96H14Q19 71 52 20H24Q12 20 8 34H3Z",
  "M20 50C-13 25 16 -7 46 4C67 11 66 34 48 45C88 72 48 113 14 93Q-9 76 20 50ZM26 54C-4 90 54 105 48 73Q46 65 26 54ZM42 41C65 10 22 -1 22 21Q22 30 42 41Z",
  "M8 97V91Q41 85 46 54C6 82 -16 7 30 2C77 -2 77 96 8 97ZM47 45C50 2 20 -2 20 30Q21 62 47 45Z",
];

export function LevelNumber({ value, className }: { value: number; className?: string }) {
  const id = useId();
  const digits = String(value).split("");
  return (
    <span className={className}>
      <span className="sr-only">{value}</span>
      <svg aria-hidden="true" viewBox={`0 0 ${digits.length * 74} 104`} className="h-full w-auto max-w-full">
        <defs>
          <linearGradient id={id} x2=".2" y2="1">
            <stop stopColor="#fff9df"/><stop offset=".34" stopColor="#e9c184"/>
            <stop offset=".55" stopColor="#fff2c9"/><stop offset=".83" stopColor="#c29254"/>
            <stop offset="1" stopColor="#ffe5ab"/>
          </linearGradient>
        </defs>
        {digits.map((digit, index) => (
          <path key={index} transform={`translate(${index * 74 + 3} 2)`} d={figures[Number(digit)]}
            fill={`url(#${id})`} fillRule="evenodd" stroke="#fff0c7" strokeWidth="1.4" />
        ))}
      </svg>
    </span>
  );
}
