// config/rule.settings.config.ts
import { IRule } from "../types/IRule"
import { IToggleItem } from "../types/IToggleItem"
import TwitchIcon from "../icons/general/TwitchIcon"
import SpotifyIcon from "../icons/general/SpotifyIcon"
import DiscordIcon from "../icons/general/DiscordIcon"
import YoutubeIcon from "../icons/general/YoutubeIcon"

export const DEFAULT_RULE_DATA: IRule = {
  domainName: "",
  processName: "",
  ruleSet: "",
  IPCidr: "",
}

export const DEFAULT_PROCESSES: Omit<IToggleItem, "isEnabled">[] = [
  { id: 0, icon: <TwitchIcon />, title: "Twitch" },
  { id: 1, icon: <SpotifyIcon />, title: "Spotify" },
  { id: 2, icon: <DiscordIcon />, title: "Discord" },
  { id: 3, icon: <YoutubeIcon />, title: "YouTube" },
]

export const CUSTOM_RULE_STORAGE_KEYS = {
  PROCESSES: "custom-rule-processes",
  ACTIVE: "custom-rule-active",
  DATA: "custom-rule-data",
}

// Функция для парсинга строк с разделителями - новая строка
export const parseNewLineSeparated = (input: string): string[] => {
  if (!input.trim()) return []
  return input
    .split("\n")
    .map(item => item.trim())
    .filter(item => item.length > 0)
}

// Функция для парсинга строк с разделителями - запятая (для обратной совместимости)
export const parseCommaSeparated = (input: string): string[] => {
  if (!input.trim()) return []
  return input
    .split(",")
    .map(item => item.trim())
    .filter(item => item.length > 0)
}
