on(release){
   if(spendable >= 7500)
   {
      spendable -= 7500;
      armortotal += 1000;
      armor += 1000;
      armorbar.gotoAndStop(101 - int(armor / armortotal * 100));
      SFXfortify.gotoAndPlay(2);
   }
}
