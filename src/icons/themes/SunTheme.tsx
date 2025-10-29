import React from "react"
import { useAppSelector } from "../../store/hooks"

const SunTheme: React.FC = () => {
  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)
  return (
    <svg
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
    >
      <g clipPath="url(#clip0_122_224)">
        <path
          d="M11.9999 17.9991C15.3136 17.9991 17.9999 15.3129 17.9999 11.9991C17.9999 8.68544 15.3136 5.99915 11.9999 5.99915C8.68617 5.99915 5.99988 8.68544 5.99988 11.9991C5.99988 15.3129 8.68617 17.9991 11.9999 17.9991Z"
          stroke={isThemeDark ? "white" : "black"}
          strokeWidth="1.5"
          strokeMiterlimit="10"
        />
        <path
          d="M2.99988 11.9991H0.999878M22.9999 11.9991H20.9999M11.9999 20.9991V22.9991M11.9999 0.999146V2.99915M5.63592 18.3631L4.2217 19.7773M19.7781 4.22097L18.3638 5.63518M5.63589 5.63519L4.22168 4.22097M19.778 19.7773L18.3638 18.3631M17.9999 11.9991C17.9999 15.3129 15.3136 17.9991 11.9999 17.9991C8.68617 17.9991 5.99988 15.3129 5.99988 11.9991C5.99988 8.68544 8.68617 5.99915 11.9999 5.99915C15.3136 5.99915 17.9999 8.68544 17.9999 11.9991Z"
          stroke={isThemeDark ? "white" : "black"}
          strokeWidth="1.5"
          strokeMiterlimit="10"
          strokeLinecap="round"
        />
      </g>
      <defs>
        <clipPath id="clip0_122_224">
          <rect
            width="24"
            height="24"
            fill="white"
            transform="translate(-0.00012207 -0.000854492)"
          />
        </clipPath>
      </defs>
    </svg>
  )
}

export default SunTheme
