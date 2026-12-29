// Live path sampler. The two Mask sliders are one-based layer mask indices.
(function () {
    var c = app.project.activeItem;
    if (!c || c.selectedLayers.length !== 1) throw Error("Select one layer.");
    var layer = c.selectedLayers[0], masks = layer.property("ADBE Mask Parade");
    if (!masks || masks.numProperties < 2) throw Error("Draw two paths in mask mode None first.");
    var group = layer.property("ADBE Effect Parade");
    app.beginUndoGroup("Bind masks to CD.Loop Flow");
    try {
        var fx = group.property("CD.Loop Flow") || group.addProperty("CD.Loop Flow");
        if (fx.numProperties < 76) throw Error("Load CD.Loop Flow 1.1 or newer.");
        for (var j=0;j<2;j++) {
            var idx = Math.round(fx.property(20+j).value);
            if (idx<1 || idx>masks.numProperties) throw Error("Choose a valid Mask index.");
            for (var i=0;i<=16;i++) {
                var pt=fx.property(43+17*j+i);
                pt.expression="thisLayer.mask(Math.round(thisProperty.propertyGroup(1)("+(20+j)+").value)).maskPath.pointOnPath("+(i/16)+")";
            }
        }
        fx.property(22).setValue(true);
        return "Bound both masks";
    } finally { app.endUndoGroup(); }
})();
