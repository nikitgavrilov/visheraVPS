import React from "react"

const FlagNetherlands: React.FC = () => {
  return (
    <svg
      width="32"
      height="23"
      viewBox="0 0 32 23"
      fill="none"
      preserveAspectRatio="xMidYMid meet"
    >
      {/* Верхняя красная полоса */}
      <rect
        width="32"
        height="7.666"
        fill="#AE1F28"
      />

      {/* Средняя белая полоса */}
      <rect
        y="7.666"
        width="32"
        height="7.666"
        fill="#EEE"
      />

      {/* Нижняя синяя полоса */}
      <rect
        y="15.332"
        width="32"
        height="7.668"
        fill="#20478B"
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

export default FlagNetherlands
