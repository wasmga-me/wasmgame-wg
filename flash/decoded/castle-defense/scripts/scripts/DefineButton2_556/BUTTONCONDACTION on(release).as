on(release){
   if(spendable >= 8000)
   {
      spendable -= 8000;
      archeryrange = 1;
      archery_._visible = 0;
      archery__._visible = 1;
      SFXpurchase.gotoAndPlay(2);
   }
}
