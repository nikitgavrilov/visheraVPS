import React from "react"
import { useAppSelector } from "../../store/hooks"

const Sun: React.FC = () => {
  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)

  return (
    <svg
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
    >
      <path
        d="M8.57 17.9309C7.01 16.8509 6 15.0409 6 13.0009C6 9.69085 8.69 7.00085 12 7.00085C15.31 7.00085 18 9.69085 18 13.0009C18 15.0509 16.97 16.8609 15.4 17.9409M12 4.00085V2.00085M3 13.0009H1M23 13.0009H21M19.7782 5.22268L18.364 6.63689M5.63602 6.63689L4.2218 5.22268M4 18.0009H20M8 21.0009H16"
        stroke={isThemeDark ? "white" : "black"}
        strokeWidth="1.5"
        strokeMiterlimit="10"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  )
}

export default Sun
