// C:\Projects\current\Vishera\src\store\store.ts

import { configureStore } from "@reduxjs/toolkit"
import themeSwitcherReducer from "./slices/themeSwitcher.slice"
import customRuleReducer from "./slices/customRule.slice"
import connectionReducer from "./slices/connection.slice"
import serversReducer from "./slices/servers.slice"
import subscriptionReducer from "./slices/subscription.slice"
import authReducer from "./slices/auth.slice"
import systemReducer from "./slices/system.slice" // <-- Импорт

export const store = configureStore({
  reducer: {
    themeSwitcher: themeSwitcherReducer,
    customRule: customRuleReducer,
    connection: connectionReducer,
    servers: serversReducer,
    subscription: subscriptionReducer,
    auth: authReducer,
    system: systemReducer, // <-- Регистрация
  },
  middleware: getDefaultMiddleware =>
    getDefaultMiddleware({
      serializableCheck: false,
    }),
})

export type RootState = ReturnType<typeof store.getState>
export type AppDispatch = typeof store.dispatch
