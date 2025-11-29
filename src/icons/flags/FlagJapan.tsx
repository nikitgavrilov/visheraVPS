import React from "react"

const FlagJapan: React.FC = () => {
  return (
    <svg
      width="32"
      height="23"
      viewBox="0 0 32 23"
      fill="none"
      preserveAspectRatio="xMidYMid meet"
    >
      {/* Белый фон */}
      <rect
        width="32"
        height="23"
        fill="white"
      />

      {/* Красный круг (Солнце) */}
      <circle
        cx="16"
        cy="11.5"
        r="7"
        fill="#BC002D"
      />

      {/* Граница (как у остальных флагов) */}
      <rect
        x="0.5"
        y="0.5"
        width="31"
        height="22"
        stroke="#E5E5E5"
        strokeWidth="1"
      />
    </svg>
  )
}

export default FlagJapan
