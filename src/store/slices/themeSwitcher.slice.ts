import { createSlice, PayloadAction } from "@reduxjs/toolkit"

interface themeSwitcherState {
  isThemeDark: boolean
}

const loadThemeFromStorage = (): boolean => {
  try {
    const saved = localStorage.getItem("theme")
    return saved === "dark"
  } catch (e) {
    console.warn("Failed to load theme from localStorage", e)
    return false
  }
}

const initialState: themeSwitcherState = {
  isThemeDark: loadThemeFromStorage(),
}

export const themeSwitcherSlice = createSlice({
  name: "themeSwitcher",
  initialState,
  reducers: {
    switchTheme(state, action: PayloadAction<boolean>) {
      state.isThemeDark = action.payload
      try {
        localStorage.setItem("theme", action.payload ? "dark" : "light")
      } catch (e) {
        console.warn("Failed to save theme to localStorage", e)
      }
    },
  },
})

export const { switchTheme } = themeSwitcherSlice.actions
export default themeSwitcherSlice.reducer
