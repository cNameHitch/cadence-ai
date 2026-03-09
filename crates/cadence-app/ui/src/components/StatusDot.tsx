import { STATUS_STYLES } from "@/lib/constants";
import type { JobStatus } from "@/lib/types";

interface StatusDotProps {
  status: JobStatus | "pending";
}

export function StatusDot({ status }: StatusDotProps) {
  const s = STATUS_STYLES[status] || STATUS_STYLES.pending;
  return (
    <div
      className="w-1.5 h-1.5 rounded-full shrink-0"
      style={{ background: s.dot }}
    />
  );
}
