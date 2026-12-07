class edu.colorado.phet.flashcommon.UpdateHandler
{
   var common;
   var installerAskLaterDays;
   var installerRecommend;
   var installerTimestamp;
   var manual;
   var receivedInstallationResponse;
   var receivedSimResponse;
   var simAskLaterDays;
   var simTimestamp;
   var versionDev;
   var versionMajor;
   var versionMinor;
   var versionRevision;
   static var SIM_REQUEST_VERSION = "1";
   static var INSTALLER_REQUEST_VERSION = "1";
   function UpdateHandler()
   {
      this.common = _level0.common;
      this.manual = false;
      this.receivedSimResponse = false;
      this.receivedInstallationResponse = false;
      _level0.updateHandler = this;
      this.common.updateHandler = this;
      if(!this.common.preferences.areUpdatesAllowed())
      {
         this.debug("UpdateHandler: not checking for updates (Preferences.areUpdatesAllowed() = false)\n");
      }
      else
      {
         this.sendStartupQuery(this.startupQueryString(true,true));
      }
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function startupQueryString(checkSim, checkInstallation)
   {
      if(!(checkSim || checkInstallation && this.common.fromFullInstallation()))
      {
         return undefined;
      }
      var _loc2_ = "<?xml version=\"1.0\"?>";
      _loc2_ += "<phet_info>";
      if(checkSim)
      {
         _loc2_ += "<sim_version request_version=\"" + SIM_REQUEST_VERSION + "\" project=\"" + this.common.getSimProject() + "\" sim=\"" + this.common.getSimName() + "\" />";
      }
      if(checkInstallation && this.common.fromFullInstallation())
      {
         _loc2_ += "<phet_installer_update request_version=\"" + INSTALLER_REQUEST_VERSION + "\" timestamp_seconds=\"" + String(this.common.getInstallationTimestamp()) + "\" />";
      }
      _loc2_ += "</phet_info>";
      _level0.debug("UpdateHandler (2): Startup query:\n" + _loc2_ + "\n");
      return _loc2_;
   }
   function sendStartupQuery(query)
   {
      if(query === undefined)
      {
         return undefined;
      }
      if(!this.common.hasFlashVars())
      {
         this.debug("UpdateHandler: could not find flash vars, will not check for updates\n");
         return undefined;
      }
      System.security.allowDomain(edu.colorado.phet.flashcommon.FlashCommon.getMainServer());
      var xml = new XML();
      xml.ignoreWhite = true;
      xml.onLoad = function(success)
      {
         var _loc3_;
         var _loc2_;
         var _loc1_;
         if(success)
         {
            _level0.debug("UpdateHandler (2): reply successfully received\n");
            _level0.debug(String(xml) + "\n");
            _level0.debugXML = xml;
            hand.receivedSimResponse = false;
            hand.receivedInstallationResponse = false;
            if(xml.childNodes[0].attributes.success != "true")
            {
               _level0.debug("WARNING UpdateHandler: phet_info_response failure\n");
               hand.showUpdateError();
               return undefined;
            }
            _loc3_ = xml.childNodes[0].childNodes;
            var hand = _level0.updateHandler;
            for(var _loc4_ in _loc3_)
            {
               _loc2_ = _loc3_[_loc4_];
               _loc1_ = _loc2_.attributes;
               if(_loc2_.nodeName == "sim_version_response")
               {
                  _level0.debug("UpdateHandler (2): received sim_version_response\n");
                  if(_loc1_.success != "true")
                  {
                     _level0.debug("WARNING UpdateHandler: sim_version_response failure\n");
                     hand.showUpdateError();
                  }
                  else
                  {
                     if(_loc1_.project != hand.common.getSimProject())
                     {
                        _level0.debug("WARNING UpdateHandler (2): Project does not match\n");
                     }
                     if(_loc1_.sim != hand.common.getSimName())
                     {
                        _level0.debug("WARNING UpdateHandler (2): Name does not match\n");
                     }
                     hand.receivedSimResponse = true;
                     hand.versionMajor = parseInt(_loc1_.version_major);
                     hand.versionMinor = parseInt(_loc1_.version_minor);
                     hand.versionDev = parseInt(_loc1_.version_dev);
                     hand.versionRevision = parseInt(_loc1_.version_revision);
                     hand.simTimestamp = parseInt(_loc1_.version_timestamp);
                     hand.simAskLaterDays = parseInt(_loc1_.ask_me_later_duration_days);
                     hand.debug("   latest: " + hand.common.zeroPadVersion(hand.versionMajor,hand.versionMinor,hand.versionDev) + " (" + String(hand.versionRevision) + ")\n");
                  }
               }
               else if(_loc2_.nodeName == "phet_installer_update_response")
               {
                  _level0.debug("UpdateHandler (2): received phet_installer_update_response\n");
                  if(_loc1_.success != "true")
                  {
                     _level0.debug("WARNING UpdateHandler: phet_installer_update_response failure\n");
                     hand.showUpdateError();
                  }
                  else
                  {
                     hand.receivedInstallationResponse = true;
                     hand.installerRecommend = _loc1_.recommend_update == "true";
                     hand.installerTimestamp = parseInt(_loc1_.timestamp_seconds);
                     hand.installerAskLaterDays = parseInt(_loc1_.ask_me_later_duration_days);
                  }
               }
               else
               {
                  _level0.debug("WARNING UpdateHandler (2): unknown child: " + _loc2_.nodeName + "\n");
                  _level0.debugLastUnknownChild = _loc2_;
               }
            }
            hand.handleResponse();
         }
         else
         {
            _level0.debug("WARNING: UpdateHandler (2): Failure to obtain latest version information\n");
            hand.showUpdateError();
         }
      };
      var _loc6_ = new XML(query);
      _loc6_.addRequestHeader("Content-type","text/xml");
      _loc6_.sendAndLoad("http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + "/services/phet-info",xml);
   }
   function manualCheckSim()
   {
      this.debug("UpdateHandler: checking manually for sim");
      this.manual = true;
      this.sendStartupQuery(this.startupQueryString(true,false));
   }
   function manualCheckInstallation()
   {
      this.debug("UpdateHandler: checking manually for installation");
      this.manual = true;
      this.sendStartupQuery(this.startupQueryString(false,true));
   }
   function handleResponse()
   {
      var _loc2_ = false;
      if(this.receivedInstallationResponse && this.common.fromFullInstallation())
      {
         this.receivedInstallationResponse = false;
         if(this.installerRecommend)
         {
            if(!this.manual && this.common.preferences.installationAskLaterElapsed() < 0)
            {
               _level0.debug("UpdateHandler: used selected ask later, installation time elapsed = " + String(this.common.preferences.installationAskLaterElapsed()) + "\n");
            }
            else
            {
               _loc2_ = true;
               this.installationUpdatesAvailable(this.installerTimestamp,this.installerAskLaterDays);
            }
         }
         else
         {
            if(this.manual)
            {
               this.showInstallationUpToDate();
               return undefined;
            }
            this.handleResponse();
         }
      }
      if(this.receivedSimResponse && !_loc2_)
      {
         this.receivedSimResponse = false;
         if(this.versionRevision == this.common.getVersionRevision())
         {
            _level0.debug("UpdateHandler: running latest version\n");
            if(this.manual)
            {
               this.showSimUpToDate();
            }
         }
         else if(this.versionRevision < this.common.getVersionRevision())
         {
            _level0.debug("WARNING UpdateHandler: running a more recent version than on the production website.\n");
            if(this.manual)
            {
               this.showSimUpToDate();
            }
         }
         else if(this.versionMajor == undefined || this.versionMinor == undefined)
         {
            _level0.debug("WARNING UpdateHandler: received undefined version information!\n");
            if(this.manual)
            {
               this.showUpdateError();
            }
         }
         else if(!this.manual && this.versionRevision == this.common.preferences.getSkippedRevision())
         {
            _level0.debug("UpdateHandler: used selected to skip this update\n");
         }
         else if(!this.manual && this.common.preferences.simAskLaterElapsed() < 0)
         {
            _level0.debug("UpdateHandler: used selected ask later, sim time elapsed = " + String(this.common.preferences.simAskLaterElapsed()) + "\n");
         }
         else
         {
            if(this.common.fromFullInstallation() && this.simTimestamp + 1800 > this.installerTimestamp)
            {
               _level0.debug("UpdateHandler: installer might not contain the most recent sim\n");
            }
            this.simUpdatesAvailable(this.versionMajor,this.versionMinor,this.versionDev,this.versionRevision,this.simAskLaterDays);
         }
      }
   }
   function simUpdatesAvailable(versionMajor, versionMinor, versionDev, versionRevision, simAskLaterDays)
   {
      this.debug("UpdateHandler: Sim Updates Available (dialog)!\n");
      edu.colorado.phet.flashcommon.CommonDialog.openUpdateSimDialog(versionMajor,versionMinor,versionDev,versionRevision,simAskLaterDays);
   }
   function installationUpdatesAvailable(installerTimestamp, installerAskLaterDays)
   {
      this.debug("UpdateHandler: Installation Updates Available (dialog)!\n");
      edu.colorado.phet.flashcommon.CommonDialog.openUpdateInstallationDialog(installerTimestamp,installerAskLaterDays);
   }
   function showUpdateError()
   {
      if(!this.manual)
      {
         return undefined;
      }
      var _loc2_ = "";
      _loc2_ += this.common.strings["get"]("VersionError1","An error was encountered while trying to obtain version information.") + "\n";
      _loc2_ += this.common.strings["get"]("VersionError2","Please try again later, or visit <a href=\'{0}\'>http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + "</a>",["asfunction:_level0.common.openExternalLink,http://" + edu.colorado.phet.flashcommon.FlashCommon.getMainServer() + ""]);
      edu.colorado.phet.flashcommon.CommonDialog.openMessageDialog(this.common.strings["get"]("Error","Error"),_loc2_,false);
   }
   function showSimUpToDate()
   {
      if(!this.manual)
      {
         return undefined;
      }
      var _loc2_ = "";
      _loc2_ += this.common.strings["get"]("MostCurrentVersion","You have the most current version ({0}) of {1}.",[this.common.getVersionString(),this.common.getSimTitle()]);
      edu.colorado.phet.flashcommon.CommonDialog.openMessageDialog(this.common.strings["get"]("UpToDate","Up To Date"),_loc2_,true);
   }
   function showInstallationUpToDate()
   {
      if(!this.manual)
      {
         return undefined;
      }
      var _loc2_ = "";
      _loc2_ += this.common.strings["get"]("MostCurrentVersion","You have the most current version ({0}) of {1}.",[edu.colorado.phet.flashcommon.FlashCommon.dateString(edu.colorado.phet.flashcommon.FlashCommon.dateOfSeconds(this.common.getInstallerCreationTimestamp())),"PhET Offline Website Installer"]);
      edu.colorado.phet.flashcommon.CommonDialog.openMessageDialog(this.common.strings["get"]("UpToDate","Up To Date"),_loc2_,true);
   }
}
