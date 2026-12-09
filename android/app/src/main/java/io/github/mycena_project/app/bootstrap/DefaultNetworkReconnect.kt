// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mycena Project
package io.github.mycena_project.app.bootstrap

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build

/**
 * Tells the node when the default network is replaced.
 * A Wi-Fi socket cannot be reused on mobile data; libp2p only notices after a timeout.
 */
class DefaultNetworkReconnect(
    context: Context,
    private val onChanged: () -> Unit,
) {
    private val connectivity =
        context.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
    private var currentHandle: Long? = null
    private var sawNetwork = false
    private var started = false

    private val callback =
        object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) {
                val handle = network.networkHandle
                val previous = currentHandle
                currentHandle = handle
                if (sawNetwork && previous != handle) {
                    onChanged()
                }
                sawNetwork = true
            }

            override fun onLost(network: Network) {
                if (currentHandle == network.networkHandle) {
                    currentHandle = null
                }
            }
        }

    fun start() {
        if (started || Build.VERSION.SDK_INT < 24) return
        connectivity.registerDefaultNetworkCallback(callback)
        started = true
    }

    fun stop() {
        if (!started) return
        runCatching { connectivity.unregisterNetworkCallback(callback) }
        started = false
    }
}
