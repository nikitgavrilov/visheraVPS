import React from "react"

export interface IToggleItem {
  id: number | string
  title: string
  icon: React.ReactNode
  isEnabled: boolean
  ruleName: string
}
