onClipEvent(enterFrame){
   geladen = _root.getBytesLoaded();
   totaal = _root.getBytesTotal();
   percentage = int(100 * geladen / totaal);
   loadtekst = percentage add " % van " add int(_root.getBytesTotal() / 1024) add " Kb";
   _root.preloaderbar._xscale = percentage;
   if(int(100 * geladen / totaal) == 100)
   {
      _root.gotoAndStop(2);
   }
}
