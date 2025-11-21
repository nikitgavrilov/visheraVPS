// C:\Projects\current\Vishera\src\store\store.ts

import { configureStore } from "@reduxjs/toolkit"
import themeSwitcherReducer from "./slices/themeSwitcher.slice"
import customRuleReducer from "./slices/customRule.slice"
import connectionReducer from "./slices/connection.slice" // <-- Важно: connection
import serversReducer from "./slices/servers.slice"
import subscriptionReducer from "./slices/subscription.slice" // <-- Важно: subscription
import authReducer from "./slices/auth.slice"

export const store = configureStore({
  reducer: {
    themeSwitcher: themeSwitcherReducer,
    customRule: customRuleReducer,
    connection: connectionReducer, // <-- Проверьте эту строку!
    servers: serversReducer,
    subscription: subscriptionReducer, // <-- И эту
    auth: authReducer,
  },
  middleware: getDefaultMiddleware =>
    getDefaultMiddleware({
      serializableCheck: false,
    }),
})

export type RootState = ReturnType<typeof store.getState>
export type AppDispatch = typeof store.dispatch
