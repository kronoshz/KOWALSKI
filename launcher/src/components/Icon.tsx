import type { ReactNode, SVGProps } from "react";

export type IconName =
  | "overview"
  | "settings"
  | "updates"
  | "diagnostics"
  | "arrow"
  | "chevron"
  | "gamepad"
  | "puzzle"
  | "activity"
  | "folder"
  | "gpu"
  | "spark"
  | "clock"
  | "shield"
  | "download"
  | "file"
  | "external";

const paths: Record<IconName, ReactNode> = {
  overview: <><rect x="3.5" y="3.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="3.5" width="7" height="11" rx="1.5"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.5"/><rect x="13.5" y="17.5" width="7" height="3" rx="1.5"/></>,
  settings: <><path d="M12 8.25a3.75 3.75 0 1 0 0 7.5 3.75 3.75 0 0 0 0-7.5Z"/><path d="m19.4 15 .05.04a1.7 1.7 0 0 1-2.4 2.4l-.05-.04a1.7 1.7 0 0 0-2.9 1.2v.15a1.7 1.7 0 0 1-3.4 0v-.08a1.7 1.7 0 0 0-2.9-1.2l-.05.04a1.7 1.7 0 1 1-2.4-2.4l.04-.05a1.7 1.7 0 0 0-1.2-2.9H4a1.7 1.7 0 0 1 0-3.4h.08a1.7 1.7 0 0 0 1.2-2.9l-.04-.05a1.7 1.7 0 1 1 2.4-2.4l.05.04a1.7 1.7 0 0 0 2.9-1.2V4a1.7 1.7 0 0 1 3.4 0v.08a1.7 1.7 0 0 0 2.9 1.2l.05-.04a1.7 1.7 0 1 1 2.4 2.4l-.04.05a1.7 1.7 0 0 0 1.2 2.9H20a1.7 1.7 0 0 1 0 3.4h-.08a1.7 1.7 0 0 0-.52 1.01Z"/></>,
  updates: <><path d="M20 7v5h-5"/><path d="M4.9 9a7.5 7.5 0 0 1 12.4-2.8L20 9M4 17v-5h5"/><path d="M19.1 15a7.5 7.5 0 0 1-12.4 2.8L4 15"/></>,
  diagnostics: <><path d="M3 12h4l2.2-6 4.6 12 2.2-6H21"/><path d="M4 4h16v16H4z"/></>,
  arrow: <><path d="M7 17 17 7M7 7h10v10"/></>,
  chevron: <path d="m9 18 6-6-6-6"/>,
  puzzle: <path d="M10 3.5a2 2 0 0 1 4 0V5h3.5A1.5 1.5 0 0 1 19 6.5V10h-1.5a2 2 0 1 0 0 4H19v3.5a1.5 1.5 0 0 1-1.5 1.5H14v-1.5a2 2 0 1 0-4 0V19H6.5A1.5 1.5 0 0 1 5 17.5V14h1.5a2 2 0 1 0 0-4H5V6.5A1.5 1.5 0 0 1 6.5 5H10V3.5Z"/>,
  gamepad: <><path d="M6.5 9.5h11a4 4 0 0 1 3.9 4.9l-.7 3a2.5 2.5 0 0 1-4.1 1.2L14 17h-4l-2.6 2.6a2.5 2.5 0 0 1-4.1-1.2l-.7-3a4 4 0 0 1 3.9-4.9Z"/><path d="M7 12.5v4m-2-2h4m6-1h.01M18 15h.01"/></>,
  activity: <path d="M3 12h4l2.2-6 4.6 12 2.2-6H21" />,
  folder: <><path d="M3 7.5A2.5 2.5 0 0 1 5.5 5H10l2 2h6.5A2.5 2.5 0 0 1 21 9.5v8a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5v-10Z"/><path d="M3.5 10h17"/></>,
  gpu: <><rect x="4" y="5" width="16" height="14" rx="2"/><circle cx="12" cy="12" r="3.5"/><path d="M8 2.5v2.5m8-2.5v2.5M8 19v2.5m8-2.5v2.5M1.5 9h2.5m-2.5 6h2.5M20 9h2.5M20 15h2.5"/></>,
  spark: <><path d="m12 3 1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8L12 3Z"/><path d="m19 16 .8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8L19 16Z"/></>,
  clock: <><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></>,
  shield: <><path d="M12 3 20 6v5.5c0 4.7-3.4 8-8 9.5-4.6-1.5-8-4.8-8-9.5V6l8-3Z"/><path d="m9 12 2 2 4-4"/></>,
  download: <><path d="M12 3v11m-4-4 4 4 4-4"/><path d="M5 17v3h14v-3"/></>,
  file: <><path d="M13 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V10Z"/><path d="M13 3v7h7M8 14h8m-8 4h8"/></>,
  external: <><path d="M14 4h6v6m-11 5L20 4"/><path d="M18 13v5a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5"/></>,
};

type IconProps = SVGProps<SVGSVGElement> & { name: IconName; size?: number };

export function Icon({ name, size = 20, ...props }: IconProps) {
  return (
    <svg
      aria-hidden="true"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.65"
      strokeLinecap="round"
      strokeLinejoin="round"
      {...props}
    >
      {paths[name]}
    </svg>
  );
}

