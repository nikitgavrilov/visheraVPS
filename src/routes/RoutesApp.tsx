// C:\Projects\current\Vishera\src\routes\RoutesApp.tsx

import React, { lazy, useEffect } from "react"
import { Route, Routes, useNavigate, useLocation } from "react-router-dom"
import { useThemeClass } from "../hooks/useThemeClass"
import ProtectedRoute from "./ProtectedRoute"
import LockScreen from "../pages/LockScreen/LockScreen"
import { useAuth } from "../hooks/tauri/useAuth"
import { useSubscriptionInfo } from "../hooks/tauri/useSubscriptionInfo"

const Home = lazy(() => import("./../pages/Home/Home"))
const Settings = lazy(() => import("./../pages/Settings/Settings"))
const RuleSettings = lazy(() => import("./../pages/RuleSettings/RuleSettings"))
const ConnectionKey = lazy(() => import("./../pages/ConnectionKey/ConnectionKey"))

const RoutesApp: React.FC = () => {
  useThemeClass()
  const navigate = useNavigate()
  const location = useLocation()

  const { isAuthenticated, loading: authLoading, initialized: authInitialized } = useAuth()
  const { isExpired, loading: subLoading } = useSubscriptionInfo()

  // Глобальная проверка для редиректа на Lock Screen
  useEffect(() => {
    // Ждем окончания первоначальных загрузок
    if (authLoading || !authInitialized) return

    // Проверяем, нажал ли пользователь "Skip" в этой сессии
    const hasSkipped = sessionStorage.getItem("skipLockScreen") === "true"

    // Если пользователь на LockScreen - не редиректим (бесконечный цикл)
    if (location.pathname === "/lock-screen") return

    // Условия для блокировки:
    // 1. Нет авторизации
    // 2. ИЛИ Подписка истекла
    const shouldLock = !isAuthenticated || (isAuthenticated && !subLoading && isExpired)

    if (shouldLock && !hasSkipped) {
      console.log("🔒 Redirecting to Lock Screen...", { isAuthenticated, isExpired })
      navigate("/lock-screen")
    }
  }, [
    isAuthenticated,
    authLoading,
    authInitialized,
    isExpired,
    subLoading,
    location.pathname,
    navigate,
  ])

  const navigationRoutes = [
    { path: "/", element: <Home /> },
    { path: "/lock-screen", element: <LockScreen /> },
    { path: "/settings", element: <Settings /> },
    {
      path: "/rules",
      element: <RuleSettings />,
      protected: true, // ProtectedRoute внутри тоже проверяет авторизацию, но наш эффект выше глобальнее
    },
    { path: "/connection-key", element: <ConnectionKey /> },
  ]

  return (
    <Routes>
      {navigationRoutes.map(route => (
        <Route
          key={route.path}
          path={route.path}
          element={
            route.protected ? <ProtectedRoute>{route.element}</ProtectedRoute> : route.element
          }
        />
      ))}
    </Routes>
  )
}

export default RoutesApp
