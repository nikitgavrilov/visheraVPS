import React from "react"

const FlagUSA: React.FC = () => {
  return (
    <svg
      width="32"
      height="23"
      viewBox="0 0 32 23"
      fill="none"
      preserveAspectRatio="xMidYMid meet"
    >
      {/* Красные полосы */}
      <rect
        width="32"
        height="2.549"
        fill="#DC4437"
      />
      <rect
        y="5.117"
        width="32"
        height="2.549"
        fill="#DC4437"
      />
      <rect
        y="15.333"
        width="32"
        height="2.549"
        fill="#DC4437"
      />
      <rect
        y="20.451"
        width="32"
        height="2.549"
        fill="#DC4437"
      />
      <rect
        y="10.216"
        width="32"
        height="2.549"
        fill="#DC4437"
      />

      {/* Белые полосы */}
      <rect
        y="2.549"
        width="32"
        height="2.549"
        fill="white"
      />
      <rect
        y="7.667"
        width="32"
        height="2.549"
        fill="white"
      />
      <rect
        y="17.883"
        width="32"
        height="2.549"
        fill="white"
      />
      <rect
        y="12.784"
        width="32"
        height="2.549"
        fill="white"
      />
      <rect
        y="22.451"
        width="32"
        height="0.549"
        fill="white"
      />

      {/* Синий кантон */}
      <rect
        width="17.231"
        height="12.784"
        fill="#2A66B7"
      />

      {/* Звезды - упрощенные для лучшей читаемости в маленьком размере */}
      <g fill="white">
        {/* Первый ряд звезд */}
        <circle
          cx="3.323"
          cy="1.706"
          r="0.6"
        />
        <circle
          cx="8.369"
          cy="1.706"
          r="0.6"
        />
        <circle
          cx="13.415"
          cy="1.706"
          r="0.6"
        />

        {/* Второй ряд звезд */}
        <circle
          cx="5.908"
          cy="5.54"
          r="0.6"
        />
        <circle
          cx="10.954"
          cy="5.54"
          r="0.6"
        />

        {/* Третий ряд звезд */}
        <circle
          cx="3.323"
          cy="9.603"
          r="0.6"
        />
        <circle
          cx="8.369"
          cy="9.603"
          r="0.6"
        />
        <circle
          cx="13.415"
          cy="9.603"
          r="0.6"
        />
      </g>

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

export default FlagUSA
