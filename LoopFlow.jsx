// Select one layer with two open, two-vertex masks in layer coordinates.
(function () {
    var c = app.project.activeItem;
    if (!c || c.selectedLayers.length !== 1) throw Error("Select one layer.");
    var layer = c.selectedLayers[0], masks = layer.property("ADBE Mask Parade");
    function rail(i) {
        if (!masks || !masks.property(i)) throw Error("Draw two open masks.");
        var s = masks.property(i).property("ADBE Mask Shape").value, v = s.vertices;
        if (v.length !== 2 || s.closed) throw Error("Use open masks with two vertices each.");
        var a = v[0], b = v[1], u = s.outTangents[0], w = s.inTangents[1];
        if (!u[0] && !u[1] && !w[0] && !w[1]) {
            u = [(b[0]-a[0])/3,(b[1]-a[1])/3];
            w = [-u[0],-u[1]];
        }
        return [a,[a[0]+u[0],a[1]+u[1]],[b[0]+w[0],b[1]+w[1]],b];
    }
    var pts = rail(1).concat(rail(2)), group = layer.property("ADBE Effect Parade");
    app.beginUndoGroup("Copy masks to CD.Loop Flow");
    try {
        var fx = group.property("CD.Loop Flow") || group.addProperty("CD.Loop Flow");
        for (var i=0;i<8;i++) fx.property(i+1).setValue(pts[i]);
        return JSON.stringify([fx.property(1).value,fx.property(8).value]);
    } finally { app.endUndoGroup(); }
})();
