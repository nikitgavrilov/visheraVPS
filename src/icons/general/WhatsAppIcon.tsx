// icons/general/WhatsAppIcon.tsx
import React from "react"

const WhatsAppIcon: React.FC = () => {
  return (
    <svg
      width="25"
      height="25"
      viewBox="0 0 32 32"
      fill="none"
    >
      <rect
        width="32"
        height="32"
        rx="6"
        fill="#25D366"
      />
      <path
        fill="#25D366"
        stroke="#FFFFFF"
        strokeWidth="2"
        d="M9 23l2-6a11 11 0 114 4z"
      />
      <path
        fill="#FFFFFF"
        d="M19 18c-1-1-2-2-3 0l-1 2c-1 1-2 2-3 0-6-3-14-15-17-19-1-2 0-3 1-3l2-1c1-1 1-2 0-3l-3-9c-1-3-2-3-3-3h-2c-1 0-2 1-3 2-7 7-4 17 1 23 1 1 7 13 21 19 10 4 12 3 15 3 3-1 7-3 8-6 1-2 2-5 1-6"
      />
    </svg>
  )
}

export default WhatsAppIcon
