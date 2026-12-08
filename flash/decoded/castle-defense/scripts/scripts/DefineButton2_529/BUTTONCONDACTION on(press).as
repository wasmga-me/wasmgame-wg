on(press){
   if(spendable >= 100)
   {
      spendable -= 100;
      armor += 50;
      if(armor > armortotal)
      {
         armor = armortotal;
      }
      armorbar.gotoAndStop(101 - int(armor / armortotal * 100));
      SFXrepair.gotoAndPlay(2);
   }
}
