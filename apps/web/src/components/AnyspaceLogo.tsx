export function AnyspaceLogo({ className = "h-8 w-8" }: { className?: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 64 64"
      fill="none"
      className={className}
      aria-hidden="true"
    >
      <rect width="64" height="64" rx="16" fill="#091119" />
      <rect
        x="2"
        y="2"
        width="60"
        height="60"
        rx="14"
        stroke="#34D399"
        strokeOpacity="0.4"
        strokeWidth="2.5"
      />
      <path
        d="M32 14L48 23.2V40.8L32 50L16 40.8V23.2L32 14Z"
        stroke="#34D399"
        strokeWidth="3"
        strokeLinejoin="round"
      />
      <path
        d="M25 27L31 32L25 37"
        stroke="#E2E8F0"
        strokeWidth="3"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M33 37H40"
        stroke="#38BDF8"
        strokeWidth="3"
        strokeLinecap="round"
      />
    </svg>
  );
}
