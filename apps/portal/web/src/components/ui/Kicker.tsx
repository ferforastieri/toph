import type { HTMLAttributes } from "react";
import { cn } from "@/lib/cn";

export function Kicker({ className, ...props }: HTMLAttributes<HTMLParagraphElement>) {
  return <p className={cn("portal-kicker mb-3.5", className)} {...props} />;
}
