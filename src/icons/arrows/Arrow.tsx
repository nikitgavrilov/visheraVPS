import React from "react"
import { useAppSelector } from "../../store/hooks"

const Arrow: React.FC = () => {
  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)
  return (
    <svg
      width="10"
      height="18"
      viewBox="0 0 10 18"
      fill="none"
    >
      <path
        d="M0.599267 -3.93898e-07C0.447146 -4.00547e-07 0.291632 0.0599432 0.175138 0.177003C-0.0584164 0.409991 -0.0584164 0.791707 0.175137 1.02526L8.15951 9.00963L0.292196 16.8775C0.0586435 17.1111 0.0586435 17.4922 0.292196 17.7258C0.52575 17.9593 0.906902 17.9593 1.14046 17.7258L9.43585 9.43376C9.66884 9.20021 9.66884 8.81849 9.43585 8.5855L1.02735 0.177003C0.907468 0.0565502 0.755347 -3.87075e-07 0.599833 -3.93873e-07L0.599267 -3.93898e-07Z"
        fill={isThemeDark ? "white" : "black"}
      />
    </svg>
  )
}

export default Arrow
