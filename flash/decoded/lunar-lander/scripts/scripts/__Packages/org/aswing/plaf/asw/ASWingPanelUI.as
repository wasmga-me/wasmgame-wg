class org.aswing.plaf.asw.ASWingPanelUI extends org.aswing.plaf.basic.BasicPanelUI
{
   static var asWingPanelUI;
   function ASWingPanelUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(asWingPanelUI == null)
      {
         asWingPanelUI = new org.aswing.plaf.asw.ASWingPanelUI();
      }
      return asWingPanelUI;
   }
}
