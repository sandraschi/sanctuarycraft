# craft.config.psd1 - per-repo settings for start.ps1 and scripts\release.ps1.
# Standard: mcp-central-docs\standards\rust-artcraft\CRAFT_START_AND_RELEASE.md
@{
    Name        = 'sanctuarycraft'
    Display     = 'SanctuaryCraft'
    AppPackage  = 'sanctuarycraft-app'
    AppBin      = 'sanctuarycraft'
    AppSmoke    = @('--smoke')
    CliPackage  = 'sanctuarycraft-mcp'
    CliBin      = 'sanctuarycraft-mcp'
    CliSmoke    = @('--db', '{db}', 'demo', '--json')
    McpPackage  = 'sanctuarycraft-mcp'
    McpBin      = 'sanctuarycraft-mcp'
    McpArgs     = @('mcp')
    McpSmoke    = @('mcp')
    Installer   = $true
    Mcpb        = $true
}
