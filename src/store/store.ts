import { configureStore } from "@reduxjs/toolkit"
import themeSwitcherReducer from "./slices/themeSwitcher.slice"

export const store = configureStore({
  reducer: {
    themeSwitcher: themeSwitcherReducer,
  },
})

export type RootState = ReturnType<typeof store.getState>
export type AppDispatch = typeof store.dispatch
