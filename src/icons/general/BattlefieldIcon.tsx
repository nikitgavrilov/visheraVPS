// icons/general/BattlefieldIcon.tsx
import React from "react"

const BattlefieldIcon: React.FC = () => {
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
        fill="#FF6B00"
      />
      <text
        x="16"
        y="20"
        textAnchor="middle"
        fill="white"
        fontSize="12"
        fontWeight="bold"
      >
        BF
      </text>
    </svg>
  )
}

export default BattlefieldIcon
