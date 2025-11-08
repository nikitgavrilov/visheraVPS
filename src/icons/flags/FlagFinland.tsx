import React from "react"

const FlagFinland: React.FC = () => {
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

      {/* Синий скандинавский крест */}
      {/* Вертикальная полоса креста */}
      <rect
        x="9"
        width="4"
        height="23"
        fill="#164FCE"
      />

      {/* Горизонтальная полоса креста */}
      <rect
        y="9"
        width="32"
        height="4"
        fill="#164FCE"
      />

      {/* Граница для консистентности */}
      <rect
        x="0.5"
        y="0.5"
        width="31"
        height="22"
        stroke="#E5E5E5"
        strokeWidth="1"
        fill="none"
      />
    </svg>
  )
}

export default FlagFinland
