import { useEffect } from "react"
import { useAppSelector } from "../store/hooks"

export const useThemeClass = () => {
  const isThemeDark = useAppSelector(state => state.themeSwitcher.isThemeDark)

  useEffect(() => {
    const body = document.body

    if (isThemeDark) {
      body?.classList.add("dark")
    } else {
      body?.classList.remove("dark")
    }
  }, [isThemeDark])
}
