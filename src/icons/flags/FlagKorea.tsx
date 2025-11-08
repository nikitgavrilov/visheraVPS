import React from "react"

const FlagKorea: React.FC = () => {
  return (
    <svg
      width="32"
      height="23"
      viewBox="0 0 32 23"
      fill="none"
      preserveAspectRatio="xMidYMid meet"
    >
      <rect
        width="32"
        height="23"
        fill="white"
      />

      {/* Красный и синий элементы - адаптированы под новые размеры */}
      <circle
        cx="16"
        cy="11.5"
        r="6"
        fill="#ED1B2F"
      />
      <path
        d="M16 5.5C13.2386 5.5 11 7.73858 11 10.5C11 13.2614 13.2386 15.5 16 15.5C18.7614 15.5 21 13.2614 21 10.5C21 7.73858 18.7614 5.5 16 5.5Z"
        fill="#2A66B7"
      />

      {/* Черные символы - упрощенные */}
      <path
        d="M10 8L12 8L12 10L10 10Z"
        fill="black"
      />
      <path
        d="M14 7L16 7L16 9L14 9Z"
        fill="black"
      />
      <path
        d="M18 8L20 8L20 10L18 10Z"
        fill="black"
      />
      <path
        d="M12 13L14 13L14 15L12 15Z"
        fill="black"
      />
      <path
        d="M16 14L18 14L18 16L16 16Z"
        fill="black"
      />

      {/* Граница */}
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

export default FlagKorea
