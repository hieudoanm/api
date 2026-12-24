package com.openapi.idea

/** Pure helpers shared by the plugin actions — kept IDE-free so they can be
 * unit-tested without the IntelliJ test framework. */
object OpenApiCli {
    val CLIENT_FORMATS = listOf(
        "postman",
        "bruno",
        "insomnia",
        "hoppscotch",
        "rest-client",
        "thunder-client",
        "yaak",
        "hurl",
        "kreya",
        "curl",
        "all",
    )

    val PREVIEW_FORMATS = listOf(
        "swagger-ui",
        "redoc",
        "scalar",
        "stoplight",
        "rapidoc",
        "all",
    )

    private val SPEC_EXTENSIONS = setOf("yaml", "yml", "json")
    private val HTTP_EXTENSIONS = setOf("http", "rest")

    fun isSpecFileName(name: String): Boolean =
        name.substringAfterLast('.', "").lowercase() in SPEC_EXTENSIONS

    fun isHttpFileName(name: String): Boolean =
        name.substringAfterLast('.', "").lowercase() in HTTP_EXTENSIONS

    /** Request names from `### Name` separator lines, in file order.
     * Unnamed separators produce "" entries — callers should filter them. */
    fun requestNames(httpSource: String): List<String> =
        httpSource.lineSequence()
            .map { it.trim() }
            .filter { it.startsWith("###") }
            .map { it.removePrefix("###").trim() }
            .toList()

    /** `open-api run <file> [-r <selector>]` */
    fun httpArgs(httpPath: String, request: String? = null): List<String> =
        buildList {
            add("run")
            add(httpPath)
            if (!request.isNullOrBlank()) {
                add("-r")
                add(request)
            }
        }

    /** `open-api convert <spec> -o <outDir> -f <format>` */
    fun convertArgs(specPath: String, outDir: String, format: String): List<String> =
        listOf("convert", specPath, "-o", outDir, "-f", format)

    /** `open-api preview <spec> -o <outDir> -f <format>` */
    fun previewArgs(specPath: String, outDir: String, format: String): List<String> =
        listOf("preview", specPath, "-o", outDir, "-f", format)

    /** Output directory for a conversion, next to the spec file. */
    fun outputDirFor(specPath: String, subdir: String): String {
        val parent = java.io.File(specPath).parentFile
        return if (parent != null) {
            java.io.File(parent, subdir).absolutePath
        } else {
            java.io.File(subdir).absolutePath
        }
    }
}
