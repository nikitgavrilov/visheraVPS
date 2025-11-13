// store/store.ts
import { configureStore } from "@reduxjs/toolkit"
import themeSwitcherReducer from "./slices/themeSwitcher.slice"
import customRuleReducer from "./slices/customRule.slice"

export const store = configureStore({
  reducer: {
    themeSwitcher: themeSwitcherReducer,
    customRule: customRuleReducer,
  },
})

export type RootState = ReturnType<typeof store.getState>
export type AppDispatch = typeof store.dispatch
