import React from "react"
import { useAppSelector } from "../../store/hooks"

const Rules: React.FC = () => {
  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)
  return (
    <svg
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
    >
      <path
        d="M2.00049 8.00098L4.00049 10.001L8.00049 6.00098M12.0005 8.00098H22.0005M2.00049 16.001L4.00049 18.001L8.00049 14.001M12.0005 16.001H22.0005"
        stroke={isThemeDark ? "white" : "black"}
        strokeWidth="1.5"
        strokeMiterlimit="10"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  )
}

export default Rules
