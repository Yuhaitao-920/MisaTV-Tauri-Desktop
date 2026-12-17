package com.misatv.plugin.spider

import android.app.Activity
import android.webkit.WebView
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class LoadSpiderArgs {
    lateinit var paths: List<String>
    lateinit var className: String
    var ext: String = ""
    var cacheDir: String = ""
    var instanceKey: String = ""
}

@InvokeArg
class InvokeSpiderArgs {
    lateinit var method: String
    var args: List<String> = emptyList()
    var className: String = ""
    var instanceKey: String = ""
}

@InvokeArg
class SyncDriveArgs {
    var cookies: Map<String, String> = emptyMap()
    var seed: Map<String, String> = emptyMap()
    var cacheDir: String = ""
}

/**
 * Tauri Android 桥：TVBox/CatVod DEX 蜘蛛运行器。
 *
 * 上游 yagami-hue/MisaTV 的方法通道等价实现：用 ART 的 DexClassLoader 直接加载
 * 加固壳 JAR（classes.dex + assets 目录下的 .so 与 .guard 文件），System.load 原生库解密
 * guard 得到真实蜘蛛，反射调用 home/category/detail/search/player；
 * 进程内起最小 HTTP server 转发壳返回的 127.0.0.1 取流地址。
 */
@TauriPlugin
class SpiderPlugin(private val activity: Activity) : Plugin(activity) {
    private val host = SpiderHost(activity)

    override fun load(webView: WebView) {
        host.bindApplication(activity.application)
    }

    private fun respond(invoke: Invoke, map: Map<String, Any?>) {
        val obj = JSObject()
        for ((k, v) in map) {
            when (v) {
                is String -> obj.put(k, v)
                is Boolean -> obj.put(k, v)
                is Number -> obj.put(k, v)
                null -> {}
                else -> obj.put(k, v.toString())
            }
        }
        invoke.resolve(obj)
    }

    @Command
    fun loadSpider(invoke: Invoke) {
        val args = invoke.parseArgs(LoadSpiderArgs::class.java)
        host.loadSpider(args.paths, args.className, args.ext, args.cacheDir, args.instanceKey) {
            respond(invoke, it)
        }
    }

    @Command
    fun invokeSpider(invoke: Invoke) {
        val args = invoke.parseArgs(InvokeSpiderArgs::class.java)
        host.invoke(args.method, args.args, args.className, args.instanceKey) {
            respond(invoke, it)
        }
    }

    @Command
    fun syncDrive(invoke: Invoke) {
        val args = invoke.parseArgs(SyncDriveArgs::class.java)
        respond(invoke, host.syncDrive(args.cookies, args.seed, args.cacheDir))
    }

    @Command
    fun unloadSpider(invoke: Invoke) {
        respond(invoke, host.unload())
    }

    @Command
    fun proxyPort(invoke: Invoke) {
        val obj = JSObject()
        obj.put("port", host.proxyPort())
        invoke.resolve(obj)
    }
}
