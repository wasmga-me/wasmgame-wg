class edu.colorado.phet.flashcommon.FlashCommon
{
   var backgroundColor;
   var commonButtons;
   var commonPosition;
   var inspector;
   var keyboardHandler;
   var preferences;
   var simStrings;
   var statistics;
   var strings;
   var updateHandler;
   static var LINK_STYLE_SHEET;
   static var NULLVAL = "null";
   var debugging = true;
   static var DISPLAY_CSS = "a:link{color:#0000FF;font-weight:bold;}" + "a:visited{color:#0000FF;font-weight:bold;}" + "a:hover{color:#0000FF;text-decoration:underline;font-weight:bold;}" + "a:active{color:#0000FF;font-weight:bold;}";
   var cachedOverrideFont = null;
   function FlashCommon(position)
   {
      this.initDebug();
      _level0.common = this;
      if(!this.hasFlashVars() && this.fromPhetWebsite() && _level0.backupSimName)
      {
         this.redirect("http://" + getMainServer() + "/sims/" + _level0.backupSimName + "/" + _level0.backupSimName + "_en.html");
      }
      Key.addListener(this);
      this.backgroundColor = org.aswing.ASColor.getASColor(230,230,230);
      LINK_STYLE_SHEET = new TextField.StyleSheet();
      LINK_STYLE_SHEET.parseCSS(DISPLAY_CSS);
      _level0.highContrastFunction = this.defaultHighContrastFunction;
      _level0.highContrast = false;
      System.security.allowDomain(getMainServer());
      this.debug("Debugging information:\n");
      this.debug("FlashCommon initializing\n");
      this.debug("Running " + this.getSimName() + " " + this.getFullVersionString() + "\n");
      this.commonPosition = position;
      this.strings = new edu.colorado.phet.flashcommon.CommonStrings();
      this.simStrings = new edu.colorado.phet.flashcommon.SimStrings();
      this.keyboardHandler = new edu.colorado.phet.flashcommon.KeyboardHandler();
      this.statistics = new edu.colorado.phet.flashcommon.Statistics();
      this.preferences = new edu.colorado.phet.flashcommon.Preferences();
      if(this.getDev())
      {
         this.debug("Development version.\n");
         this.inspector = new edu.colorado.phet.flashcommon.Inspector();
      }
      if(this.simStrings.stringExists("ksu.credits"))
      {
         this.debug("This is a KSU translation. Showing the dialog.\n");
         this.displayKSULogo();
      }
      else
      {
         this.debug("Not a KSU translation\n");
      }
   }
   function initDebug()
   {
      var _loc3_;
      var _loc4_;
      if(this.debugging)
      {
         _loc3_ = 50;
         _root.createTextField("debugs",104384,_loc3_,_loc3_,Stage.width - 2 * _loc3_,Stage.height - 2 * _loc3_);
         _loc4_ = _root.debugs.getTextFormat();
         _loc4_.font = "Arial";
         _root.debugs.setTextFormat(_loc4_);
         _root.debugs._visible = false;
         _root.debugs.background = true;
         _root.debugs.wordWrap = true;
         _root.debugs.multiline = true;
         _root.debugs.border = true;
         _level0.debug = function(str)
         {
            _root.debugs.text += str;
            _root.debugs.scroll += 100;
            _root.debugs.html = true;
         };
      }
      else
      {
         _level0.debug = function(str)
         {
         };
         _root.debugs._visible = false;
      }
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function displayKSULogo()
   {
      _level0.createEmptyMovieClip("logoHolder",_level0.getNextHighestDepth() + 10);
      var logoHolder = _level0.logoHolder;
      logoHolder.attachMovie("LogoECSME","logo0",logoHolder.getNextHighestDepth() + 10);
      var _loc2_ = logoHolder.logo0;
      _loc2_._x = Stage.width / 2;
      _loc2_._y = Stage.height / 2;
      var _loc5_ = 28;
      logoHolder.createTextField("translatedBy",logoHolder.getNextHighestDepth(),Stage.width / 2 - _loc2_._width / 2,Stage.height / 2 - _loc2_._height / 2 - _loc5_,_loc2_._width,_loc5_);
      var _loc4_ = logoHolder.translatedBy;
      _loc4_.text = this.strings["get"]("TranslatedBy","Translated by");
      var _loc6_ = new TextFormat();
      _loc6_.size = 20;
      _loc6_.font = "Arial";
      _loc4_.selectable = false;
      _loc4_.setTextFormat(_loc6_);
      logoHolder.beginFill(15658734);
      logoHolder.lineStyle(1,0);
      var _loc9_ = Stage.height / 2 - _loc2_._height / 2 - _loc5_;
      var _loc7_ = Stage.height / 2 + _loc2_._height / 2;
      var _loc10_ = Stage.width / 2 - _loc2_._width / 2;
      var _loc8_ = Stage.width / 2 + _loc2_._width / 2;
      var _loc3_ = 15;
      logoHolder.moveTo(_loc10_ - _loc3_,_loc9_ - _loc3_);
      logoHolder.lineTo(_loc8_ + _loc3_,_loc9_ - _loc3_);
      logoHolder.lineTo(_loc8_ + _loc3_,_loc7_ + _loc3_);
      logoHolder.lineTo(_loc10_ - _loc3_,_loc7_ + _loc3_);
      logoHolder.endFill();
      logoHolder.onRelease = function()
      {
         logoHolder._visible = false;
      };
      setInterval(function()
      {
         logoHolder._visible = false;
      }
      ,4000);
   }
   function postAgreement()
   {
      this.updateHandler = new edu.colorado.phet.flashcommon.UpdateHandler();
      this.statistics.sendSessionStart();
      this.commonButtons = new edu.colorado.phet.flashcommon.CommonButtons(this.commonPosition);
   }
   function fromPhetWebsite()
   {
      var _loc2_ = new LocalConnection().domain();
      var _loc3_ = _loc2_ == getMainServer() || _loc2_ == getMainServer() + "." || _loc2_ == "phet.colorado" || _loc2_ == "phet";
      return _loc3_ || this.fromDevWebsite();
   }
   function fromDevWebsite()
   {
      var _loc1_ = new LocalConnection().domain();
      return _loc1_ == "www.colorado.edu";
   }
   function fromFullInstallation()
   {
      return !this.fromPhetWebsite() && !this.isPlaceholder(_level0.installationTimestamp) && this.null_replace(_level0.installationTimestamp) != NULLVAL;
   }
   function fromStandaloneJar()
   {
      return _level0.simDeployment == "standalone-jar";
   }
   function isPlaceholder(str)
   {
      return str.substr(0,2) == "@@" && str.substr(-2,2) == "@@";
   }
   function onKeyDown()
   {
      if(!this.getDev())
      {
         return undefined;
      }
      if((Key.getCode() == 33 || Key.getCode() == 121) && Key.isDown(16))
      {
         _level0.debugs._visible = !_level0.debugs._visible;
      }
      if(Key.getCode() == 120 && Key.isDown(16))
      {
         this.updateHandler.simUpdatesAvailable(5,10,0,0,0);
      }
      if(Key.getCode() == 36 && Key.isDown(16))
      {
         this.updateHandler.installationUpdatesAvailable(1234567890,0,0);
      }
      if(Key.getCode() == 37 && Key.isDown(16))
      {
         this.updateHandler.showUpdateError();
      }
      if(Key.getCode() == 38 && Key.isDown(16))
      {
         this.updateHandler.showSimUpToDate();
      }
      if(Key.getCode() == 40 && Key.isDown(16))
      {
         this.updateHandler.showInstallationUpToDate();
      }
   }
   function zeroPadVersion(versionMajor, versionMinor, versionDev)
   {
      var _loc1_ = "";
      _loc1_ += String(versionMajor) + ".";
      _loc1_ += versionMinor <= 9 ? "0" + String(versionMinor) : String(versionMinor);
      if(versionDev != null && versionDev != undefined)
      {
         _loc1_ += "." + (versionDev <= 9 ? "0" + String(versionDev) : String(versionDev));
      }
      return _loc1_;
   }
   function getShortVersionString()
   {
      return this.zeroPadVersion(this.getVersionMajor(),this.getVersionMinor());
   }
   function getVersionString()
   {
      return this.zeroPadVersion(this.getVersionMajor(),this.getVersionMinor(),this.getVersionDev());
   }
   function getFullVersionString()
   {
      return this.getVersionString() + " (" + String(this.getVersionRevision()) + ")";
   }
   static function getMainServer()
   {
      return "phet.colorado.edu";
   }
   function simWebsiteURL()
   {
      return "http://" + getMainServer() + "/services/sim-website-redirect.php?project=" + this.getSimProject() + "&sim=" + this.getSimName() + "&request_version=1";
   }
   function getLocale()
   {
      var _loc2_ = this.getLanguage();
      if(this.getCountry() != NULLVAL)
      {
         _loc2_ += "_" + this.getCountry();
      }
      return _loc2_;
   }
   function null_replace(val)
   {
      if(val === undefined || val === null)
      {
         return NULLVAL;
      }
      return val;
   }
   function getSimProject()
   {
      return _level0.simName;
   }
   function getSimName()
   {
      return _level0.simName;
   }
   function getLanguage()
   {
      return _level0.languageCode;
   }
   function getCountry()
   {
      return this.null_replace(_level0.countryCode);
   }
   function getVersionMajor()
   {
      return parseInt(_level0.versionMajor);
   }
   function getVersionMinor()
   {
      return parseInt(_level0.versionMinor);
   }
   function getVersionDev()
   {
      return parseInt(_level0.versionDev);
   }
   function getVersionRevision()
   {
      return parseInt(_level0.versionRevision);
   }
   function getSimXML()
   {
      return _level0.internationalization;
   }
   function getCommonXML()
   {
      return _level0.commonStrings;
   }
   function getDeployment()
   {
      if(this.fromFullInstallation())
      {
         return "phet-installation";
      }
      if(this.fromDevWebsite())
      {
         return "phet-development-website";
      }
      return _level0.simDeployment;
   }
   function getDev()
   {
      if(_level0.simDev == "false" || _level0.simDev == "0")
      {
         return false;
      }
      return true;
   }
   function getDistributionTag()
   {
      if(this.isPlaceholder(_level0.simDistributionTag) || this.null_replace(_level0.simDistributionTag) == NULLVAL)
      {
         return null;
      }
      return _level0.simDistributionTag;
   }
   function getInstallationTimestamp()
   {
      if(this.null_replace(_level0.installationTimestamp) == NULLVAL || this.isPlaceholder(_level0.installationTimestamp))
      {
         return null;
      }
      return parseInt(_level0.installationTimestamp);
   }
   function getInstallerCreationTimestamp()
   {
      if(this.null_replace(_level0.installerCreationTimestamp) == NULLVAL || this.isPlaceholder(_level0.installerCreationTimestamp))
      {
         return null;
      }
      return parseInt(_level0.installerCreationTimestamp);
   }
   function getVersionTimestamp()
   {
      if(this.null_replace(_level0.versionTimestamp) == NULLVAL)
      {
         return null;
      }
      return parseInt(_level0.versionTimestamp);
   }
   function getBGColor()
   {
      return parseInt(_level0.bgcolor);
   }
   function getAgreementVersion()
   {
      return parseInt(_level0.agreementVersion);
   }
   function getAgreementText()
   {
      var _loc2_ = this.stripNewlines(edu.colorado.phet.flashcommon.SoftwareAgreement.agreementText);
      return this.stringReplace(_loc2_,"href=\"","href=\"asfunction:_level0.common.openExternalLink,");
   }
   function getCreditsText()
   {
      return this.strings.format(_level0.creditsText,[this.strings["get"]("SoftwareDevelopment","Software Development"),this.strings["get"]("DesignTeam","Design Team"),this.strings["get"]("LeadDesign","Lead Design"),this.strings["get"]("Interviews","Interviews")]);
   }
   function getSimTitle()
   {
      if(_level0.simTitle == undefined)
      {
         return this.getSimName();
      }
      return _level0.simTitle;
   }
   static function dateString(date)
   {
      var _loc3_ = new String(date.getYear() + 1900);
      var _loc2_ = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"][date.getMonth()];
      return _loc2_ + " " + String(date.getDate()) + ", " + _loc3_;
   }
   static function dateOfSeconds(seconds)
   {
      return new Date(seconds * 1000);
   }
   static function dateOfMilliseconds(milliseconds)
   {
      return new Date(milliseconds);
   }
   function hasFlashVars()
   {
      return _level0.languageCode !== undefined && _level0.simName !== undefined;
   }
   function prepareTranslatedTextField(field)
   {
      var _loc3_ = field.getTextFormat();
      if(this.getLanguage() == "en")
      {
         field.setTextFormat(_loc3_);
      }
      else if(field.embedFonts == false)
      {
         field.setTextFormat(_loc3_);
      }
      else
      {
         field.embedFonts = false;
         field.setTextFormat(_loc3_);
      }
      this.fixLocaleFont(field);
   }
   function stripNewlines(str)
   {
      var _loc3_ = "";
      var _loc1_ = 0;
      while(_loc1_ < str.length)
      {
         if(!(str.charCodeAt(_loc1_) == 10 || str.charCodeAt(_loc1_) == 13))
         {
            _loc3_ += str.charAt(_loc1_);
         }
         _loc1_ = _loc1_ + 1;
      }
      return _loc3_;
   }
   function stringReplace(str, pattern, replacement)
   {
      var _loc4_ = "";
      var _loc1_ = str;
      var _loc2_;
      while(_loc1_.indexOf(pattern) != -1)
      {
         _loc2_ = _loc1_.indexOf(pattern);
         _loc4_ += _loc1_.slice(0,_loc2_);
         _loc4_ += replacement;
         _loc1_ = _loc1_.substring(_loc2_ + pattern.length);
      }
      _loc4_ += _loc1_;
      return _loc4_;
   }
   function openExternalLink(str)
   {
      getURL(str,"_blank");
   }
   function redirect(str)
   {
      getURL(str,"_self");
   }
   function defaultHighContrastFunction(contrast)
   {
      _level0.highContrast = contrast;
      _level0.debug("Contrast changing to: " + contrast + "\n");
      var _loc1_;
      var _loc4_;
      var _loc2_;
      if(contrast)
      {
         _loc1_ = 3;
         _loc4_ = 64;
         _loc2_ = _loc4_ - 128 * _loc1_;
         _level0.transform.colorTransform = new flash.geom.ColorTransform(_loc1_,_loc1_,_loc1_,1,_loc2_,_loc2_,_loc2_,1);
      }
      else
      {
         _level0.transform.colorTransform = new flash.geom.ColorTransform(1,1,1,1,0,0,0,0);
      }
   }
   function existingSystemFont(preferredFonts)
   {
      var _loc3_ = TextField.getFontList();
      var _loc1_;
      var _loc2_;
      for(var _loc6_ in preferredFonts)
      {
         _loc1_ = preferredFonts[_loc6_];
         for(var _loc4_ in _loc3_)
         {
            _loc2_ = _loc3_[_loc4_];
            if(_loc1_ == _loc2_)
            {
               _level0.debug("Found good system font: " + _loc1_ + "\n");
               return _loc1_;
            }
         }
         _level0.debug("Could not find: " + _loc1_ + "\n");
      }
      return undefined;
   }
   function getOverrideFont()
   {
      var _loc2_;
      var _loc3_;
      if(this.getLocale() == "km")
      {
         if(this.cachedOverrideFont == null)
         {
            _loc2_ = ["Khmer OS","MoolBoran","Limon"];
            _loc3_ = this.existingSystemFont(_loc2_);
            this.cachedOverrideFont = _loc3_;
         }
         return this.cachedOverrideFont;
      }
      return undefined;
   }
   function fixLocaleFont(field)
   {
      var _loc2_ = this.getOverrideFont();
      var _loc3_;
      if(_loc2_)
      {
         _loc3_ = field.getTextFormat();
         _loc3_.font = _loc2_;
         field.setTextFormat(_loc3_);
      }
   }
}
