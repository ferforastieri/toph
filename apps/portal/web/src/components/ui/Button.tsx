import type { ButtonHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

type Variant = "primary" | "secondary" | "ghost" | "danger";

export function buttonStyles(variant: Variant = "secondary", large = false) {
  return cn(
    "toph-button inline-flex min-h-16 min-w-[min(250px,100%)] items-center justify-center gap-3 px-[clamp(2.25rem,14%,4rem)] py-4 font-toph text-[.84rem] enabled:active:translate-y-px disabled:cursor-not-allowed",
    large && "min-h-[70px] min-w-[min(300px,100%)] text-[clamp(.8rem,1vw,.96rem)]",
    `toph-button--${variant}`,
  );
}

export function Button({
  className,
  variant = "secondary",
  large = false,
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant; large?: boolean }) {
  return <button className={cn(buttonStyles(variant, large), className)} {...props} />;
}
