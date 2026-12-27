// The KlikBand watch face runs outside the app and cannot read its storage, so
// the app leaves the place in use, with how to calculate for it, in a small
// file: numbers and codes on the first line, the place's name on the second.
// The face finds it at /data/quickapp/files/<package>/watchface.txt.
import file from '@system.file'

const FACE_FILE = 'internal://files/watchface.txt'

export function faceText(city) {
  return [city.lat, city.lng, city.tz, city.custom ? 1 : 0, city.method, city.asr, city.hijriOffset, city.highland ? 1 : 0].join(' ') + '\n' + city.name
}

let written = ''

export function writeFaceFile(city) {
  const text = faceText(city)
  if (text === written) return
  written = text
  try {
    file.writeText({ uri: FACE_FILE, text, fail: () => (written = '') })
  } catch (e) {}
}
