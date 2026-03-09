import { C } from "@/lib/constants";

type Variant = "default" | "primary" | "success" | "danger";

interface ButtonProps {
  children: React.ReactNode;
  onClick?: (e: React.MouseEvent) => void;
  variant?: Variant;
  className?: string;
  style?: React.CSSProperties;
}

const VARIANT_STYLES: Record<Variant, { bg: string; border: string; color: string }> = {
  default: { bg: C.bgCard, border: C.border, color: C.textDim },
  primary: { bg: C.goldBg, border: `${C.gold}40`, color: C.gold },
  success: { bg: C.greenBg, border: `${C.green}40`, color: C.green },
  danger: { bg: C.redBg, border: `${C.red}40`, color: C.red },
};

export function Button({
  children,
  onClick,
  variant = "default",
  className = "",
  style,
}: ButtonProps) {
  const s = VARIANT_STYLES[variant];
  return (
    <button
      onClick={onClick}
      className={`rounded-[5px] px-3 py-[5px] text-[11px] font-mono cursor-pointer transition-all duration-150 hover:brightness-110 ${className}`}
      style={{
        background: s.bg,
        border: `1px solid ${s.border}`,
        color: s.color,
        ...style,
      }}
    >
      {children}
    </button>
  );
}
