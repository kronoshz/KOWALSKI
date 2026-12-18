/** A marca do KOWALSKI: um K inclinado, vermelho com a perna branca, o mesmo do ícone do aplicativo. */
export function BrandMark({ small = false }: { small?: boolean }) {
  return (
    <span className={`brand-mark${small ? " brand-mark--small" : ""}`} aria-hidden="true">
      <svg viewBox="64 64 896 896" fill="none">
        <defs>
          <linearGradient id="brand-bg" x1="0" y1="0" x2="0.8" y2="1">
            <stop offset="0" stopColor="#1c0a0c" />
            <stop offset="1" stopColor="#060505" />
          </linearGradient>
          <linearGradient id="brand-hot" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0" stopColor="#ff2b3c" />
            <stop offset="1" stopColor="#b0000f" />
          </linearGradient>
          <clipPath id="brand-tile"><rect x="64" y="64" width="896" height="896" rx="232" /></clipPath>
        </defs>
        <rect x="64" y="64" width="896" height="896" rx="232" fill="url(#brand-bg)" />
        <rect x="65.5" y="65.5" width="893" height="893" rx="230.5" stroke="#fff" strokeOpacity="0.1" strokeWidth="3" />
        <g clipPath="url(#brand-tile)">
          <g transform="translate(512 512) skewX(-9) translate(-512 -512)">
            <path d="M296 232h140v560H296z" fill="url(#brand-hot)" />
            <path d="M436 500L610 232h166L566 556z" fill="url(#brand-hot)" />
            <path d="M520 510L780 792H610L446 612z" fill="#fff" fillOpacity="0.92" />
          </g>
        </g>
      </svg>
    </span>
  );
}
