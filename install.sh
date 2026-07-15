#!/usr/bin/env bash
# 从 GitHub Releases 安装 mac（仅 macOS）
set -euo pipefail

REPO="${MAC_REPO:-wanglsh97/mac}"
INSTALL_DIR="${MAC_INSTALL_DIR:-${HOME}/.local/bin}"
VERSION="${1:-latest}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "错误：mac 仅支持 macOS" >&2
  exit 1
fi

case "$(uname -m)" in
  arm64 | aarch64) TARGET="aarch64-apple-darwin" ;;
  x86_64) TARGET="x86_64-apple-darwin" ;;
  *)
    echo "错误：不支持的 CPU 架构 $(uname -m)" >&2
    exit 1
    ;;
esac

if [[ "${VERSION}" == "latest" ]]; then
  API_URL="https://api.github.com/repos/${REPO}/releases/latest"
else
  API_URL="https://api.github.com/repos/${REPO}/releases/tags/${VERSION}"
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT

echo "正在查询 ${REPO} 的发布信息（${VERSION}）…"
HTTP_CODE="$(curl -sS -o "${TMP_DIR}/release.json" -w "%{http_code}" "${API_URL}" || true)"
if [[ "${HTTP_CODE}" == "404" ]]; then
  echo "错误：尚未找到 GitHub Release（HTTP 404）。" >&2
  echo "请确认已发布版本：https://github.com/${REPO}/releases" >&2
  echo "或指定已有标签，例如：bash install.sh v0.1.0" >&2
  exit 1
fi
if [[ "${HTTP_CODE}" != "200" ]]; then
  echo "错误：查询 Release 失败（HTTP ${HTTP_CODE}）" >&2
  exit 1
fi
TAG="$(sed -n 's/.*"tag_name":[[:space:]]*"\([^"]*\)".*/\1/p' "${TMP_DIR}/release.json" | head -n1)"
if [[ -z "${TAG}" ]]; then
  echo "错误：无法解析 release tag" >&2
  exit 1
fi

ASSET="mac-${TAG}-${TARGET}.tar.gz"
DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${TAG}/${ASSET}"

echo "正在下载 ${ASSET}…"
curl -fsSL "${DOWNLOAD_URL}" -o "${TMP_DIR}/${ASSET}"

echo "正在解压并安装到 ${INSTALL_DIR}…"
mkdir -p "${INSTALL_DIR}"
tar -xzf "${TMP_DIR}/${ASSET}" -C "${TMP_DIR}"
BIN_PATH="$(find "${TMP_DIR}" -type f -name mac | head -n1)"
if [[ -z "${BIN_PATH}" ]]; then
  echo "错误：压缩包中未找到 mac 可执行文件" >&2
  exit 1
fi
install -m 755 "${BIN_PATH}" "${INSTALL_DIR}/mac"

echo "已安装：${INSTALL_DIR}/mac（${TAG} / ${TARGET}）"

case ":${PATH}:" in
  *":${INSTALL_DIR}:"*) ;;
  *)
    echo
    echo "提示：${INSTALL_DIR} 不在 PATH 中。可把下面一行加入 ~/.zshrc 后执行 source ~/.zshrc："
    echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
    ;;
esac

echo
echo "验证：mac --help"
"${INSTALL_DIR}/mac" --help || true
