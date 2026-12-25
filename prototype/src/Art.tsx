import { Disc3, LifeBuoy } from "lucide-react";
export function Logo({ kind: k }: { kind: string }) {
  if (k === "local") return <Disc3 size={22} />;
  if (k === "rescue")
    return <LifeBuoy size={23} color="#ff5362" strokeWidth={3} />;
  return (
    <svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true">
      {k === "ubuntu" ? (
        <>
          <circle cx="12" cy="12" r="12" fill="#ed541b" />
          <circle
            cx="12"
            cy="12"
            r="6.2"
            fill="none"
            stroke="white"
            strokeWidth="2.2"
          />
          {[0, 120, 240].map((r) => (
            <g key={r} transform={`rotate(${r} 12 12)`}>
              <circle cx="4.6" cy="12" r="2.25" fill="white" stroke="#ed541b" />
              <path d="M14 8L16 5" stroke="#ed541b" />
            </g>
          ))}
        </>
      ) : k === "fedora" ? (
        <>
          <path fill="#438bd6" d="M0 24V12A12 12 0 1 1 12 24Z" />
          <path
            d="M18 6a3.5 3.5 0 0 0-6 2.5v7a3.5 3.5 0 1 1-3.5-3.5h7"
            fill="none"
            stroke="white"
            strokeWidth="2.3"
            strokeLinecap="round"
          />
        </>
      ) : (
        <path
          fill={k === "win" ? "#259aff" : "#00adee"}
          d={
            k === "win"
              ? "M1 1h10.3v10.3H1zm11.7 0H23v10.3H12.7zM1 12.7h10.3V23H1zm11.7 0H23V23H12.7z"
              : "M1 4l9-1.3v8.6H1zm10.3-1.5L23 1v10.3H11.3zM1 12.5h9V21l-9-1.3zm10.3 0H23V23l-11.7-1.7z"
          }
        />
      )}
    </svg>
  );
}
export function Threads() {
  return (
    <svg
      className="threads"
      viewBox="0 0 600 200"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id="loom">
          <stop stopColor="#37e4d3" stopOpacity="0" />
          <stop offset=".48" stopColor="#37e4d3" />
          <stop offset="1" stopColor="#38d9c5" />
        </linearGradient>
      </defs>
      {Array.from({ length: 25 }, (_, i) => (
        <g key={i} fill="none" strokeWidth=".72">
          <path
            stroke="url(#loom)"
            opacity=".38"
            d={`M0 ${70 + i * 4} C210 ${-120 + i * 6} 250 ${310 - i * 4} 630 ${20 + i * 2}`}
          />
          <path
            stroke="#8796ff"
            opacity=".39"
            d={`M120 ${220 + i * 3} Q300 ${-60 + i * 2} 640 ${130 + i * 4}`}
          />
        </g>
      ))}
    </svg>
  );
}
