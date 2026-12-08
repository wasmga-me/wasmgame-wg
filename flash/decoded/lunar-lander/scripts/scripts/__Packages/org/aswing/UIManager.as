class org.aswing.UIManager
{
   static var lookAndFeel;
   static var lookAndFeelDefaults;
   function UIManager()
   {
   }
   static function setLookAndFeel(laf)
   {
      lookAndFeel = laf;
      setLookAndFeelDefaults(laf.getDefaults());
   }
   static function getLookAndFeel()
   {
      checkLookAndFeel();
      return lookAndFeel;
   }
   static function getDefaults()
   {
      return getLookAndFeelDefaults();
   }
   static function getLookAndFeelDefaults()
   {
      checkLookAndFeel();
      return lookAndFeelDefaults;
   }
   static function setLookAndFeelDefaults(d)
   {
      lookAndFeelDefaults = d;
   }
   static function checkLookAndFeel()
   {
      if(lookAndFeel == null)
      {
         setLookAndFeel(new org.aswing.plaf.asw.ASWingLookAndFeel());
      }
   }
   static function §get§(key)
   {
      return getDefaults()["get"](key);
   }
   static function getUI(target)
   {
      return getDefaults().getUI(target);
   }
   static function getBoolean(key)
   {
      return getDefaults().getBoolean(key);
   }
   static function getNumber(key)
   {
      return getDefaults().getNumber(key);
   }
   static function getBorder(key)
   {
      return getDefaults().getBorder(key);
   }
   static function getColor(key)
   {
      return getDefaults().getColor(key);
   }
   static function getFont(key)
   {
      return getDefaults().getFont(key);
   }
   static function getIcon(key)
   {
      return getDefaults().getIcon(key);
   }
   static function getInsets(key)
   {
      return getDefaults().getInsets(key);
   }
   static function getInstance(key, args)
   {
      return getDefaults().getInstance(key);
   }
}
