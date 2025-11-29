// icons/general/BattlefieldIcon.tsx
import React from "react"
import { useAppSelector } from "../../store/hooks"

const BattlefieldIcon: React.FC = () => {
  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)
  return (
    <svg
      width="25"
      height="25"
      viewBox="0 0 24 24"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
    >
      <path
        d="m16.635 6.162 -5.928 9.377H4.24l1.508 -2.3h4.024l1.474 -2.335H2.264L0.79 13.239h2.156L0 17.84h12.072l4.563 -7.259 1.652 2.66h-1.401l-1.473 2.299h4.347l1.473 2.3H24zm-11.461 0.107L3.7 8.604l9.52 -0.035 1.474 -2.3z"
        fill={isThemeDark ? "white" : "black"}
        strokeWidth="1"
      />
    </svg>
  )
}

export default BattlefieldIcon
