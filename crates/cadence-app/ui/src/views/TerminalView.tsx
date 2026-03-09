import { useRef, useEffect } from "react";
import { C } from "@/lib/constants";
import { useAppStore } from "@/store";
import type { TerminalLine } from "@/lib/types";

const LINE_COLORS: Record<string, string> = {
  success: C.green,
  warn: "#fbbf24",
  error: C.red,
  info: C.purple,
  prompt: C.gold,
  system: C.textMuted,
};

const LINE_PREFIXES: Record<string, string> = {
  prompt: "\u03BB",
  system: "#",
};

export function TerminalView() {
  const { termLines } = useAppStore();
  const bottomRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [termLines.length]);

  return (
    <div className="p-3.5 text-xs leading-[1.9] h-full overflow-auto">
      {termLines.map((line, i) => (
        <TermLine key={i} line={line} />
      ))}

      {/* Cursor */}
      <div className="flex items-center gap-2 mt-1">
        <span style={{ color: C.gold }}>{"\u03BB"}</span>
        <span
          className="inline-block w-[7px] h-[15px] animate-blink"
          style={{ background: C.gold }}
        />
      </div>

      <div ref={bottomRef} />
    </div>
  );
}

function TermLine({ line }: { line: TerminalLine }) {
  const color = LINE_COLORS[line.type] || C.textMuted;
  const prefix = LINE_PREFIXES[line.type] || "\u2502";

  return (
    <div style={{ color }}>
      <span className="text-text-muted mr-2 select-none">{prefix}</span>
      {line.text}
    </div>
  );
}
