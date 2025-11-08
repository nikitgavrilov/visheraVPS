import React from "react"

const FlagHK: React.FC = () => {
  return (
    <svg
      width="32"
      height="23"
      viewBox="0 0 32 23"
      fill="none"
      preserveAspectRatio="xMidYMid meet"
    >
      {/* Красный фон */}
      <rect
        width="32"
        height="23"
        fill="#F0371D"
      />

      {/* Упрощенный цветок баухинии - 5 лепестков */}
      <g fill="white">
        {/* Центр */}
        <circle
          cx="16"
          cy="11.5"
          r="2"
          fill="white"
        />

        {/* Лепестки */}
        <ellipse
          cx="16"
          cy="7.5"
          rx="2"
          ry="3"
          transform="rotate(0 16 7.5)"
        />
        <ellipse
          cx="20.5"
          cy="9.5"
          rx="2"
          ry="3"
          transform="rotate(72 20.5 9.5)"
        />
        <ellipse
          cx="21"
          cy="14.5"
          rx="2"
          ry="3"
          transform="rotate(144 21 14.5)"
        />
        <ellipse
          cx="17"
          cy="17.5"
          rx="2"
          ry="3"
          transform="rotate(216 17 17.5)"
        />
        <ellipse
          cx="12.5"
          cy="15"
          rx="2"
          ry="3"
          transform="rotate(288 12.5 15)"
        />
      </g>

      {/* Маленькие красные элементы в центре */}
      <circle
        cx="16"
        cy="11.5"
        r="1"
        fill="#F0371D"
      />

      {/* Граница */}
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

export default FlagHK
