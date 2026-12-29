package com.mathlog.app

import android.app.Activity
import android.os.Bundle
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/**
 * Activité générée : affiche la sortie du programme Mathlog et permet de le
 * relancer. Le cœur (MathlogProgram.kt) est du Kotlin pur, sans import Android :
 * il compile aussi pour la JVM (tests/parité) et pour du code non-Android.
 */
class MainActivity : Activity() {
    private lateinit var out: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        out = TextView(this).apply {
            textSize = 16f
            setPadding(24, 24, 24, 24)
        }
        val run = Button(this).apply {
            text = "Run"
            setOnClickListener { out.text = MathlogProgram.runMathlog() }
        }
        val scroll = ScrollView(this)
        scroll.addView(out)
        val root = LinearLayout(this)
        root.orientation = LinearLayout.VERTICAL
        root.addView(run)
        root.addView(scroll, 1)
        setContentView(root)
        out.text = MathlogProgram.runMathlog()
    }
}