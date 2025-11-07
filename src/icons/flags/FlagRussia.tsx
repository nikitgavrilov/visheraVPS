import React from "react"

const FlagRussia: React.FC = () => {
  return (
    <svg
      width="32"
      height="23"
      viewBox="0 0 32 23"
      fill="none"
      preserveAspectRatio="xMidYMid meet"
    >
      {/* Верхняя белая полоса */}
      <rect
        width="32"
        height="7.475"
        fill="#F3F2F8"
      />

      {/* Средняя синяя полоса */}
      <rect
        y="7.475"
        width="32"
        height="8.05"
        fill="#2A66B7"
      />

      {/* Нижняя красная полоса */}
      <rect
        y="15.525"
        width="32"
        height="7.475"
        fill="#DC4437"
      />

      {/* Граница для консистентности с другими флагами */}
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

export default FlagRussia
