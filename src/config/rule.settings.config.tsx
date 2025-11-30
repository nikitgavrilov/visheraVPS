import { IRule } from "../types/IRule"
import { IToggleItem } from "../types/IToggleItem"
import TwitchIcon from "../icons/general/TwitchIcon"
import SpotifyIcon from "../icons/general/SpotifyIcon"
import DiscordIcon from "../icons/general/DiscordIcon"
import YoutubeIcon from "../icons/general/YoutubeIcon"
import TelegramIcon from "../icons/general/TelegramIcon"
import InstagramIcon from "../icons/general/InstagramIcon"
import XIcon from "../icons/general/XIcon"
import SteamIcon from "../icons/general/SteamIcon"
import TikTokIcon from "../icons/general/TikTokIcon"
import WhatsAppIcon from "../icons/general/WhatsAppIcon"
import GPTIcon from "./../icons/general/GPTICon"
import ChromeIcon from "../icons/general/ChromeIcon"
import SafariIcon from "../icons/general/SafariIcon"
import BattlefieldIcon from "../icons/general/BattlefieldIcon"
import PUBGIcon from "../icons/general/PUBGIcon"
import WarzoneIcon from "../icons/general/WarzoneIcon"
import ApexIcon from "../icons/general/ApexIcon"
import FortniteIcon from "../icons/general/FortniteIcon"
import RainbowSixIcon from "../icons/general/RainbowSixIcon"
// Добавляем импорт
import HuntIcon from "../icons/general/HuntIcon"

export const DEFAULT_RULE_DATA: IRule = {
  domainName: "",
  processName: "",
  ruleSet: "",
  IPCidr: "",
}

export const DEFAULT_PROCESSES: Omit<IToggleItem, "isEnabled">[] = [
  { id: 0, icon: <TwitchIcon />, title: "Twitch", ruleName: "Twitch" },
  { id: 1, icon: <SpotifyIcon />, title: "Spotify", ruleName: "Spotify" },
  { id: 2, icon: <DiscordIcon />, title: "Discord", ruleName: "Discord" },
  { id: 3, icon: <YoutubeIcon />, title: "YouTube", ruleName: "YouTube" },
  { id: 4, icon: <TelegramIcon />, title: "Telegram", ruleName: "Telegram" },
  { id: 5, icon: <InstagramIcon />, title: "Instagram", ruleName: "Instagram" },
  { id: 6, icon: <XIcon />, title: "X", ruleName: "X" },
  { id: 7, icon: <SteamIcon />, title: "Steam", ruleName: "Steam" },
  { id: 8, icon: <TikTokIcon />, title: "TikTok", ruleName: "TikTok" },
  { id: 9, icon: <WhatsAppIcon />, title: "WhatsApp", ruleName: "WhatsApp" },
  { id: 10, icon: <GPTIcon />, title: "ChatGPT", ruleName: "ChatGPT" },
  { id: 11, icon: <ChromeIcon />, title: "Chrome", ruleName: "Chrome" },
  { id: 12, icon: <SafariIcon />, title: "Safari", ruleName: "Safari" },
  { id: 13, icon: <BattlefieldIcon />, title: "Battlefield 6", ruleName: "Battlefield 6" },
  { id: 14, icon: <BattlefieldIcon />, title: "Battlefield 2042", ruleName: "Battlefield 2042" },
  { id: 15, icon: <PUBGIcon />, title: "PUBG: Battlegrounds", ruleName: "PUBG:Battlegrounds" },
  {
    id: 16,
    icon: <WarzoneIcon />,
    title: "Call of Duty: Warzone",
    ruleName: "Call of Duty: Warzone",
  },
  { id: 17, icon: <ApexIcon />, title: "Apex Legends", ruleName: "Apex Legends" },
  { id: 18, icon: <FortniteIcon />, title: "Fortnite", ruleName: "Fortnite" },
  {
    id: 19,
    icon: <RainbowSixIcon />,
    title: "Tom Clancy's Rainbow Six Siege",
    ruleName: "Tom Clancy’s Rainbow Six Siege",
  },
  // Новая запись
  {
    id: 20,
    icon: <HuntIcon />,
    title: "Hunt: Showdown",
    ruleName: "Hunt: Showdown",
  },
]

export const CUSTOM_RULE_STORAGE_KEYS = {
  PROCESSES: "custom-rule-processes",
  ACTIVE: "custom-rule-active",
  DATA: "custom-rule-data",
}

export const parseNewLineSeparated = (input: string): string[] => {
  if (!input.trim()) return []
  return input
    .split("\n")
    .map(item => item.trim())
    .filter(item => item.length > 0)
}

export const parseCommaSeparated = (input: string): string[] => {
  if (!input.trim()) return []
  return input
    .split(",")
    .map(item => item.trim())
    .filter(item => item.length > 0)
}
