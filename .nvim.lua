-- Project-local Neovim config (loaded because of `exrc`).
-- First time in this repo, run `:trust` to allow it.
--
-- Debugs the Rust package that owns the current buffer:
--   open any file inside day_XX/ (or notes/sandbox/), press <F5>, pick
--   "Debug current package (codelldb)".

local notify_level = vim.log.levels

local function notify_error(msg)
  vim.notify("[rust-dap] " .. msg, notify_level.ERROR)
end

-- nvim-dap is only loaded for some filetypes by default; load it for this project.
local ok_lazy, lazy = pcall(require, "lazy")
if ok_lazy then
  lazy.load({ plugins = { "nvim-dap", "nvim-dap-ui" } })
end

local ok_dap, dap = pcall(require, "dap")
if not ok_dap then
  vim.notify("[rust-dap] nvim-dap is not available", notify_level.WARN)
  return
end

-- System CodeLLDB (/usr/local/bin -> /opt/codelldb). Mason's copy is earlier on PATH inside Neovim.
local codelldb_adapter = {
  type = "server",
  host = "127.0.0.1",
  port = "${port}",
  executable = {
    command = "/usr/local/bin/codelldb",
    args = { "--port", "${port}" },
  },
}
dap.adapters.codelldb = codelldb_adapter
vim.g.rustaceanvim = vim.tbl_deep_extend("force", vim.g.rustaceanvim or {}, {
  dap = { adapter = codelldb_adapter },
})

---Nearest Cargo.toml above the current buffer (or the cwd for unnamed buffers).
---@return string|nil
local function current_manifest()
  local name = vim.api.nvim_buf_get_name(0)
  local start = name ~= "" and vim.fs.dirname(name) or vim.fn.getcwd()
  return vim.fs.find("Cargo.toml", { upward = true, path = start, type = "file" })[1]
end

---@class RustPackage
---@field name string
---@field bin string
---@field dir string
---@field manifest string
---@field target_dir string

---Resolve the package that owns the current buffer.
---@return RustPackage|nil
local function current_package()
  local manifest = current_manifest()
  if not manifest then
    notify_error("No Cargo.toml above the current file")
    return nil
  end

  local res = vim
    .system({ "cargo", "metadata", "--no-deps", "--format-version", "1", "--manifest-path", manifest }, { text = true })
    :wait()
  if res.code ~= 0 then
    notify_error("cargo metadata failed:\n" .. res.stderr)
    return nil
  end

  local meta = vim.json.decode(res.stdout)
  for _, pkg in ipairs(meta.packages) do
    if pkg.manifest_path == manifest then
      local bin = nil
      for _, target in ipairs(pkg.targets) do
        if vim.tbl_contains(target.kind, "bin") then
          bin = target.name
          break
        end
      end
      if not bin then
        notify_error(pkg.name .. " has no binary target")
        return nil
      end
      return {
        name = pkg.name,
        bin = bin,
        dir = vim.fs.dirname(manifest),
        manifest = manifest,
        target_dir = meta.target_directory,
      }
    end
  end

  notify_error(manifest .. " is a workspace root, not a package. Open a file inside a package.")
  return nil
end

---Build the current package in debug mode. Returns false (and reports) on failure.
---@param pkg RustPackage
---@return boolean
local function build(pkg)
  vim.notify("cargo build " .. pkg.name, notify_level.INFO)
  local res = vim
    .system({ "cargo", "build", "--manifest-path", pkg.manifest, "--bin", pkg.bin }, { text = true })
    :wait()
  if res.code ~= 0 then
    notify_error("build failed:\n" .. res.stderr)
    return false
  end
  return true
end

---@return string|dap.ABORT
local function program_path()
  local pkg = current_package()
  if not pkg or not build(pkg) then
    return dap.ABORT
  end
  return pkg.target_dir .. "/debug/" .. pkg.bin
end

---Run from the package directory so relative paths like input.txt resolve.
---@return string
local function package_dir()
  local pkg = current_package()
  return pkg and pkg.dir or vim.fn.getcwd()
end

dap.configurations.rust = {
  {
    name = "Debug current package (codelldb)",
    type = "codelldb",
    request = "launch",
    program = program_path,
    cwd = package_dir,
    stopOnEntry = false,
    sourceLanguages = { "rust" },
  },
}
