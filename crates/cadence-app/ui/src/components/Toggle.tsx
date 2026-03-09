import { C } from "@/lib/constants";

interface ToggleProps {
  on: boolean;
  onToggle: (e?: React.MouseEvent) => void;
}

export function Toggle({ on, onToggle }: ToggleProps) {
  return (
    <button
      onClick={(e) => {
        e.stopPropagation();
        onToggle(e);
      }}
      className="relative shrink-0 cursor-pointer border-none transition-colors duration-200"
      style={{
        width: 36,
        height: 20,
        borderRadius: 10,
        background: on ? C.gold : "#2a2b33",
      }}
    >
      <div
        className="absolute top-[2px] rounded-full bg-white shadow-[0_1px_3px_rgba(0,0,0,0.4)] transition-[left] duration-200"
        style={{
          width: 16,
          height: 16,
          left: on ? 18 : 2,
        }}
      />
    </button>
  );
}
