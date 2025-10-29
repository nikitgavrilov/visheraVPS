import React from "react"
import { useAppSelector } from "../../store/hooks"

const DoneArrow: React.FC = () => {
  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)
  return (
    <svg
      width="19"
      height="14"
      viewBox="0 0 19 14"
      fill="none"
    >
      <path
        d="M18.6108 0.230077C18.3016 -0.0766924 17.7995 -0.0766924 17.4904 0.230077L6.28076 11.3652L1.35216 6.50646C1.04304 6.19969 0.540955 6.19969 0.231838 6.50646C-0.0772793 6.81323 -0.0772793 7.30984 0.231838 7.61583L5.72291 13.0284C6.0289 13.3313 6.53803 13.3313 6.84401 13.0284L18.6107 1.33944C18.9207 1.03346 18.9207 0.536064 18.6108 0.230077C18.9207 0.536064 18.3016 -0.0766924 18.6108 0.230077Z"
        fill={isThemeDark ? "white" : "black"}
      />
    </svg>
  )
}

export default DoneArrow
