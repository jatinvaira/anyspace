export function AnyspaceLogo({ className = "h-8 w-8" }: { className?: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 64 64"
      fill="none"
      className={className}
      aria-hidden="true"
    >
      <rect width="64" height="64" rx="14" fill="#111318" />
      <path
        d="M32 13L49 22.8V41.2L32 51L15 41.2V22.8L32 13Z"
        stroke="#FFFFFF"
        strokeWidth="3"
        strokeLinejoin="round"
      />
      <path
        d="M24.5 27L31 32L24.5 37"
        stroke="#60A5FA"
        strokeWidth="3"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M33 37H40.5"
        stroke="#FB923C"
        strokeWidth="3"
        strokeLinecap="round"
      />
    </svg>
  );
}
