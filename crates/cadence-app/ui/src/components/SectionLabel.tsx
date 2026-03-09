interface SectionLabelProps {
  children: React.ReactNode;
  className?: string;
}

export function SectionLabel({ children, className = "" }: SectionLabelProps) {
  return (
    <div
      className={`text-[9px] text-text-muted uppercase tracking-[1.6px] font-semibold mb-2.5 ${className}`}
    >
      {children}
    </div>
  );
}
