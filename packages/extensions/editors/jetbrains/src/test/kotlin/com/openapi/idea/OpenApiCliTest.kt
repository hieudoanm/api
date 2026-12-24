package com.openapi.idea

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class OpenApiCliTest {
    @Test
    fun `client formats cover all ten clients plus all`() {
        assertEquals(11, OpenApiCli.CLIENT_FORMATS.size)
        assertTrue(OpenApiCli.CLIENT_FORMATS.containsAll(listOf("postman", "curl", "all")))
    }

    @Test
    fun `preview formats cover all five docs UIs plus all`() {
        assertEquals(6, OpenApiCli.PREVIEW_FORMATS.size)
        assertTrue(OpenApiCli.PREVIEW_FORMATS.containsAll(listOf("swagger-ui", "rapidoc", "all")))
    }

    @Test
    fun `isSpecFileName accepts yaml yml and json`() {
        assertTrue(OpenApiCli.isSpecFileName("openapi.yaml"))
        assertTrue(OpenApiCli.isSpecFileName("openapi.yml"))
        assertTrue(OpenApiCli.isSpecFileName("spec.JSON"))
        assertFalse(OpenApiCli.isSpecFileName("spec.txt"))
        assertFalse(OpenApiCli.isSpecFileName("noext"))
    }

    @Test
    fun `convertArgs builds the open-api convert command line`() {
        assertEquals(
            listOf("convert", "/s/spec.yaml", "-o", "/s/open-api-collections", "-f", "postman"),
            OpenApiCli.convertArgs("/s/spec.yaml", "/s/open-api-collections", "postman"),
        )
    }

    @Test
    fun `previewArgs builds the open-api preview command line`() {
        assertEquals(
            listOf("preview", "/s/spec.json", "-o", "/s/open-api-docs", "-f", "redoc"),
            OpenApiCli.previewArgs("/s/spec.json", "/s/open-api-docs", "redoc"),
        )
    }

    @Test
    fun `outputDirFor places the output dir next to the spec`() {
        val dir = OpenApiCli.outputDirFor("/project/apis/petstore.yaml", "open-api-collections")
        assertTrue(dir.endsWith("open-api-collections"))
        assertTrue(dir.startsWith("/project/apis"))
    }

    @Test
    fun `outputDirFor falls back to cwd for a bare filename`() {
        val dir = OpenApiCli.outputDirFor("petstore.yaml", "open-api-collections")
        assertTrue(dir.endsWith("open-api-collections"))
    }

    @Test
    fun `isHttpFileName accepts http and rest extensions`() {
        assertTrue(OpenApiCli.isHttpFileName("requests.http"))
        assertTrue(OpenApiCli.isHttpFileName("api.REST"))
        assertFalse(OpenApiCli.isHttpFileName("spec.yaml"))
        assertFalse(OpenApiCli.isHttpFileName("noext"))
    }

    @Test
    fun `requestNames extracts separator names in order`() {
        val src = """
            ### Get user
            GET https://x.test/u/1

            ###
            POST https://x.test/u

            ### Delete all
            DELETE https://x.test/u
        """.trimIndent()
        assertEquals(listOf("Get user", "", "Delete all"), OpenApiCli.requestNames(src))
    }

    @Test
    fun `httpArgs builds run command with and without selector`() {
        assertEquals(
            listOf("run", "/s/req.http"),
            OpenApiCli.httpArgs("/s/req.http"),
        )
        assertEquals(
            listOf("run", "/s/req.http", "-r", "Get user"),
            OpenApiCli.httpArgs("/s/req.http", "Get user"),
        )
        assertEquals(
            listOf("run", "/s/req.http"),
            OpenApiCli.httpArgs("/s/req.http", "  "),
        )
    }
}
