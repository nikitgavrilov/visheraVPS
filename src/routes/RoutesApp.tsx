import React from "react"
import Home from "../pages/Home/Home"
import { Route, Routes } from "react-router-dom"
import Settings from "../pages/Settings/Settings"
import RuleSettings from "../pages/RuleSettings/RuleSettings"
import { useThemeClass } from "../hooks/useThemeClass"
import ConnectionKey from "../pages/ConnectionKey/ConnectionKey"

const RoutesApp: React.FC = () => {
  useThemeClass()

  const navigationRoutes = [
    { path: "/", element: <Home /> },
    { path: "/settings", element: <Settings /> },
    { path: "/rules", element: <RuleSettings /> },
    { path: "/connection-key", element: <ConnectionKey /> },
  ]

  return (
    <Routes>
      {navigationRoutes.map(route => (
        <Route
          key={route.path}
          path={route.path}
          element={route.element}
        />
      ))}
    </Routes>
  )
}

export default RoutesApp
