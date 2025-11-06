import React from "react"

const FlagSerbia: React.FC = () => {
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
        fill="#C6363C"
      />

      {/* Средняя синяя полоса */}
      <rect
        y="7.666"
        width="32"
        height="7.666"
        fill="#0C4076"
      />

      {/* Нижняя белая полоса */}
      <rect
        y="15.332"
        width="32"
        height="7.668"
        fill="#EEE"
      />

      {/* Упрощенный герб - белый двуглавый орел */}
      <g
        fill="white"
        stroke="#0C4076"
        strokeWidth="0.3"
      >
        {/* Тело орла */}
        <ellipse
          cx="16"
          cy="11.5"
          rx="3"
          ry="2.5"
        />

        {/* Головы орлов */}
        <circle
          cx="13.5"
          cy="9"
          r="1"
        />
        <circle
          cx="18.5"
          cy="9"
          r="1"
        />

        {/* Клювы */}
        <path
          d="M12.5 9L11.5 8.5M19.5 9L20.5 8.5"
          stroke="#0C4076"
          strokeWidth="0.5"
        />

        {/* Короны */}
        <path
          d="M13 7.5L13.5 7L14 7.5M18 7.5L18.5 7L19 7.5"
          stroke="#0C4076"
          strokeWidth="0.3"
        />

        {/* Крылья */}
        <path
          d="M13 12.5Q14 14 16 14Q18 14 19 12.5"
          fill="none"
        />

        {/* Лапы */}
        <path
          d="M15 13.5L14.5 15M17 13.5L17.5 15"
          stroke="#0C4076"
          strokeWidth="0.3"
        />

        {/* Хвост */}
        <path
          d="M16 13.5L15.5 14.5L16.5 14.5Z"
          fill="#0C4076"
        />
      </g>

      {/* Упрощенный крест на груди орла */}
      <g
        fill="#C6363C"
        stroke="#C6363C"
        strokeWidth="0.2"
      >
        <rect
          x="15.5"
          y="10.5"
          width="1"
          height="3"
        />
        <rect
          x="14.5"
          y="11.5"
          width="3"
          height="1"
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

export default FlagSerbia
