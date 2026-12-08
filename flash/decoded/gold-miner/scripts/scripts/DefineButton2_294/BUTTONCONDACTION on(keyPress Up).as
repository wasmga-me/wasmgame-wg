on(keyPress "<Up>"){
   set("/:stick",NaN);
   _root.dynMov.prevFrame();
   _root.miner.m.gotoAndPlay("throw");
   nextFrame();
}
