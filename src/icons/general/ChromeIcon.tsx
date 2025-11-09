// icons/general/ChromeIcon.tsx
import React from "react"

const ChromeIcon: React.FC = () => {
  return (
    <svg
      width="25"
      height="25"
      viewBox="0 0 32 32"
      fill="none"
    >
      <circle
        cx="16"
        cy="16"
        r="14"
        fill="white"
      />
      <circle
        cx="16"
        cy="16"
        r="12"
        fill="#4285F4"
      />
      <path
        d="M16 8c4.42 0 8 3.58 8 8s-3.58 8-8 8-8-3.58-8-8 3.58-8 8-8zm0 2c-3.31 0-6 2.69-6 6s2.69 6 6 6 6-2.69 6-6-2.69-6-6-6z"
        fill="white"
      />
      <circle
        cx="16"
        cy="16"
        r="4"
        fill="#4285F4"
      />
    </svg>
  )
}

export default ChromeIcon
