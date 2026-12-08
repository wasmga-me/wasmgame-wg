class org.aswing.plaf.asw.ASWingCheckBoxUI extends org.aswing.plaf.basic.BasicCheckBoxUI
{
   static var asWingCheckBoxUI;
   function ASWingCheckBoxUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(asWingCheckBoxUI == null)
      {
         asWingCheckBoxUI = new org.aswing.plaf.asw.ASWingCheckBoxUI();
      }
      return asWingCheckBoxUI;
   }
}
