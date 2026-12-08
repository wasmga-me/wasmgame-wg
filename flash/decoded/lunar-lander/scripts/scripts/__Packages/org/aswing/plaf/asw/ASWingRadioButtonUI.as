class org.aswing.plaf.asw.ASWingRadioButtonUI extends org.aswing.plaf.basic.BasicRadioButtonUI
{
   static var asWingRadioButtonUI;
   function ASWingRadioButtonUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(asWingRadioButtonUI == null)
      {
         asWingRadioButtonUI = new org.aswing.plaf.asw.ASWingRadioButtonUI();
      }
      return asWingRadioButtonUI;
   }
}
