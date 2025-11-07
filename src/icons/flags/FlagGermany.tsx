import React from "react"

const FlagGermany: React.FC = () => {
  return (
    <svg
      width="32"
      height="23"
      viewBox="0 0 32 23"
      fill="none"
      preserveAspectRatio="xMidYMid meet"
    >
      {/* Верхняя черная полоса */}
      <rect
        width="32"
        height="7.666"
        fill="#141414"
      />

      {/* Средняя красная полоса */}
      <rect
        y="7.666"
        width="32"
        height="7.666"
        fill="#ED1F24"
      />

      {/* Нижняя желтая полоса */}
      <rect
        y="15.332"
        width="32"
        height="7.668"
        fill="#FFCD05"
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

export default FlagGermany
