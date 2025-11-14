import React from "react"

const FlagRomania: React.FC = () => {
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

      {/* Синяя часть */}
      <rect
        width="10.6667"
        height="23"
        fill="#002B7F"
      />

      {/* Желтая часть */}
      <rect
        x="10.6667"
        width="10.6667"
        height="23"
        fill="#FCD116"
      />

      {/* Красная часть */}
      <rect
        x="21.3333"
        width="10.6667"
        height="23"
        fill="#CE1126"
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

export default FlagRomania
