import { cn } from "@/lib/cn";

type WaterBackdropProps = {
  className?: string;
  imagePosition?: string;
  subtle?: boolean;
  fixed?: boolean;
};

/** Shared cinematic background used by every portal route. */
export function WaterBackdrop({ className, imagePosition = "bg-center", subtle = false, fixed = false }: WaterBackdropProps) {
  return (
    <div className={cn("pointer-events-none inset-0 -z-30 overflow-hidden", fixed ? "fixed" : "absolute", className)} aria-hidden="true">
      <div className={cn("absolute inset-0 bg-[url('/media/landing/solmar.webp')] bg-cover", imagePosition, subtle && "opacity-35")} />
      <div className={cn(
        "absolute inset-0 z-10",
        subtle
          ? "bg-[linear-gradient(180deg,#012d2280,#011e18db)]"
          : "bg-[radial-gradient(ellipse_at_50%_38%,#81f4c21a,transparent_38%),linear-gradient(180deg,#02291f3d,#022c23b3_72%,#011e18ed)]",
      )} />
      <div className="absolute inset-x-0 bottom-0 z-20 h-px bg-gradient-to-r from-transparent via-[#d1b36f]/70 to-transparent" />
    </div>
  );
}
