import React from "react"

const FlagKazakhstan: React.FC = () => {
  return (
    <svg
      width="32"
      height="23"
      viewBox="0 0 32 23"
      fill="none"
      preserveAspectRatio="xMidYMid meet"
    >
      {/* Синий фон */}
      <rect
        width="32"
        height="23"
        fill="#00AFCA"
      />

      {/* Золотое солнце с лучами - упрощенная версия */}
      <circle
        cx="16"
        cy="11.5"
        r="5"
        fill="#FFCC4D"
      />

      {/* Золотой орнамент - сильно упрощенный для соответствия размерам */}
      <circle
        cx="16"
        cy="11.5"
        r="3"
        fill="none"
        stroke="#FFCC4D"
        strokeWidth="0.5"
      />

      {/* Лучи солнца */}
      <g fill="#FFCC4D">
        <rect
          x="15.5"
          y="6"
          width="1"
          height="2"
          rx="0.5"
        />
        <rect
          x="15.5"
          y="15"
          width="1"
          height="2"
          rx="0.5"
        />
        <rect
          x="20"
          y="10.5"
          width="2"
          height="1"
          rx="0.5"
        />
        <rect
          x="10"
          y="10.5"
          width="2"
          height="1"
          rx="0.5"
        />
        <rect
          x="18.5"
          y="8"
          width="1.5"
          height="1"
          rx="0.5"
          transform="rotate(45 18.5 8)"
        />
        <rect
          x="18.5"
          y="15"
          width="1.5"
          height="1"
          rx="0.5"
          transform="rotate(-45 18.5 15)"
        />
        <rect
          x="13.5"
          y="8"
          width="1.5"
          height="1"
          rx="0.5"
          transform="rotate(-45 13.5 8)"
        />
        <rect
          x="13.5"
          y="15"
          width="1.5"
          height="1"
          rx="0.5"
          transform="rotate(45 13.5 15)"
        />
      </g>

      {/* Золотой орел - сильно упрощенный символ */}
      <path
        d="M16 9.5C16 9.5 14 11 14 12C14 13 15 14 16 14C17 14 18 13 18 12C18 11 16 9.5 16 9.5Z"
        fill="#FFCC4D"
        stroke="#FFCC4D"
        strokeWidth="0.3"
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

export default FlagKazakhstan
