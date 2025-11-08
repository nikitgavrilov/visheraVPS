// RoutesApp.tsx
import React, { lazy } from "react"
import { Route, Routes } from "react-router-dom"
import { useThemeClass } from "../hooks/useThemeClass"
import ProtectedRoute from "./ProtectedRoute"

const Home = lazy(() => import("./../pages/Home/Home"))
const Settings = lazy(() => import("./../pages/Settings/Settings"))
const RuleSettings = lazy(() => import("./../pages/RuleSettings/RuleSettings"))
const ConnectionKey = lazy(() => import("./../pages/ConnectionKey/ConnectionKey"))

const RoutesApp: React.FC = () => {
  useThemeClass()

  const navigationRoutes = [
    { path: "/", element: <Home /> },
    { path: "/settings", element: <Settings /> },
    {
      path: "/rules",
      element: <RuleSettings />,
      protected: true,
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
