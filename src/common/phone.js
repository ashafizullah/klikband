// Messages from the KlikBand plugin for AstroBox on the phone, over
// @system.interconnect. Each message is a JSON string with a `type`:
//   getState     -> replies { type: 'state', app, version, place, method, asr,
//                clockOffset, settings } (clockOffset: the band clock's hours
//                from UTC; settings: the keys of SETTINGS below)
//   setLocation  { name, lat, lng, tz, method, asr } -> saves and selects the
//                place, replies { type: 'locationSaved', ok, name }
//   setSettings  { settings } with any of the keys of SETTINGS -> saves them,
//                replies { type: 'settingsSaved', ok, settings }
// The band opens the link itself when the phone sends something and closes
// it about a second later, so replies go out at once, from a copy of the
// place and settings kept here rather than from storage. Replies are the only
// confirmation the phone gets, since send() on the band does not report
// success reliably.
import interconnect from '@system.interconnect'
import app from '@system.app'
import vibrator from '@system.vibrator'
import prompt from '@system.prompt'
import { LANGUAGES, STRINGS, SCRIPTS, loadLanguage, saveLanguage, loadScript, saveScript } from './i18n.js'
import { loadCity, savePhoneCity, validPlace } from './cities.js'
import { loadHijriOffset, saveHijriOffset } from './hijri.js'
import {
  CLOCK_FORMATS,
  loadClockFormat,
  saveClockFormat,
  CLOCK_THEME_ORDER,
  loadClockTheme,
  saveClockTheme
} from './screen.js'
import { onSettingsChange } from './settings.js'
import { writeFaceFile } from './watchface.js'

let link = null
let current = null
let settings = {}
let version = 0
let newLanguage = ''

// The settings the phone can read and change, besides the place: how each is
// checked, loaded and saved
const SETTINGS = {
  language: { valid: (v) => LANGUAGES.some((l) => l.code === v), load: loadLanguage, save: saveLanguage },
  script: { valid: (v) => SCRIPTS.indexOf(v) >= 0, load: loadScript, save: saveScript },
  clockFormat: { valid: (v) => CLOCK_FORMATS.indexOf(v) >= 0, load: loadClockFormat, save: saveClockFormat },
  clockTheme: { valid: (v) => CLOCK_THEME_ORDER.indexOf(v) >= 0, load: loadClockTheme, save: saveClockTheme },
  hijriOffset: { valid: (v) => [-2, -1, 0, 1, 2].indexOf(v) >= 0, load: loadHijriOffset, save: saveHijriOffset }
}

// A setting was saved, here or on a page
export function settingsChanged() {
  version += 1
  loadCity((city) => {
    current = city
    writeFaceFile(city)
  })
  Object.keys(SETTINGS).forEach((key) => SETTINGS[key].load((value) => (settings[key] = value)))
}

export function settingsVersion() {
  return version
}

// The language just sent from the phone, once, for the pages' shared copy
export function languageFromPhone() {
  const language = newLanguage
  newLanguage = ''
  return language
}

// send() takes an object (a JSON string is dropped without an error); the
// phone receives it as JSON text
function reply(data) {
  try {
    link.send({ data, fail: () => {} })
  } catch (e) {}
}

function sendState() {
  let versionName = ''
  try {
    versionName = app.getInfo().versionName
  } catch (e) {}
  const place = current ? { name: current.name, lat: current.lat, lng: current.lng, tz: current.tz, custom: !!current.custom } : null
  const clockOffset = -new Date().getTimezoneOffset() / 60
  reply({ type: 'state', app: 'klikband', version: versionName, place, method: current && current.method, asr: current && current.asr, clockOffset, settings })
}

function setLocation(msg) {
  const place = { name: msg.name, lat: msg.lat, lng: msg.lng, tz: msg.tz, method: msg.method, asr: msg.asr, highland: msg.highland === true }
  if (!validPlace(place)) {
    reply({ type: 'locationSaved', ok: false, error: 'invalid place' })
    return
  }
  reply({ type: 'locationSaved', ok: true, name: place.name })
  savePhoneCity(place)
  loadLanguage((lang) => announce(STRINGS[lang].locationSet.replace('{name}', place.name)))
}

function announce(message) {
  try {
    vibrator.vibrate({ mode: 'short' })
  } catch (e) {}
  try {
    prompt.showToast({ message, duration: 3000 })
  } catch (e) {}
}

function setSettings(sent) {
  const keys = Object.keys(SETTINGS).filter((key) => sent && sent[key] !== undefined)
  if (!keys.length || !keys.every((key) => SETTINGS[key].valid(sent[key]))) {
    reply({ type: 'settingsSaved', ok: false, error: 'invalid settings' })
    return
  }
  keys.forEach((key) => (settings[key] = sent[key]))
  reply({ type: 'settingsSaved', ok: true, settings })
  if (keys.indexOf('language') >= 0) newLanguage = sent.language
  keys.forEach((key) => SETTINGS[key].save(sent[key]))
  announce(STRINGS[settings.language || 'id'].settingsSet)
}

function receive(event) {
  const data = event && event.data !== undefined ? event.data : event
  let msg = data
  if (typeof data === 'string') {
    try {
      msg = JSON.parse(data)
    } catch (e) {
      return
    }
  }
  if (!msg || typeof msg !== 'object') return
  if (msg.type === 'getState') sendState()
  else if (msg.type === 'setLocation') setLocation(msg)
  else if (msg.type === 'setSettings') setSettings(msg.settings)
}

// Called once from app.ux; does nothing where interconnect is unavailable
export function listenToPhone() {
  settingsChanged()
  onSettingsChange(settingsChanged)
  try {
    link = interconnect.instance()
    link.onmessage = receive
  } catch (e) {
    link = null
  }
}
